use crate::wire::Reply;
use hoardling::{
    Failure,
    engine::ServiceQuery,
    fortuneo::{self, Field},
    provider::Provider,
};
use std::{
    ffi::{CString, c_char},
    sync::{
        Mutex, MutexGuard, PoisonError,
        atomic::{AtomicU64, Ordering},
        mpsc::{self, Receiver, Sender},
    },
    thread,
    time::Duration,
};
use zeroize::Zeroizing;

const CLOSED: Failure = "Sign-in or refresh ended. Start again to connect.";
const INPUT_TIMEOUT: Duration = Duration::from_secs(300);
static SERIAL: AtomicU64 = AtomicU64::new(1);
static ACTIVE: Mutex<Option<Session>> = Mutex::new(None);

struct Session {
    id: u64,
    commands: Sender<Command>,
    events: Option<Receiver<Reply>>,
    phase: Phase,
    paused: bool,
}

#[derive(PartialEq)]
enum Phase {
    Waiting,
    Answer,
    Refresh,
}

enum Command {
    Answer(Zeroizing<String>),
    Refresh,
    Service(ServiceQuery),
    Action(hoardling::engine::Action),
}

fn active() -> MutexGuard<'static, Option<Session>> {
    ACTIVE.lock().unwrap_or_else(PoisonError::into_inner)
}

fn current(slot: &mut Option<Session>, id: u64) -> Option<&mut Session> {
    slot.as_mut().filter(|session| session.id == id)
}

fn run(mut bank: Box<dyn Provider>, events: Sender<Reply>, commands: Receiver<Command>) {
    let mut ask = |question| {
        let name = [
            (Field::CustomerId, "customer"),
            (Field::Password, "password"),
            (Field::ConfirmSms, "confirm"),
            (Field::SmsCode, "code"),
        ]
        .into_iter()
        .find(|(field, _)| field.question() == question)
        .ok_or(CLOSED)?
        .1;
        events.send(Reply::Prompt(name)).map_err(|_| CLOSED)?;
        match commands.recv_timeout(INPUT_TIMEOUT) {
            Ok(Command::Answer(answer)) => Ok(answer),
            _ => Err(CLOSED),
        }
    };
    let mut connection = match bank.connect(&mut ask) {
        Ok(connection) => connection,
        Err(message) => {
            let _ = events.send(Reply::stopped(message));
            return;
        }
    };
    let mut event = match connection.session_minutes() {
        Some(minutes) => Reply::Session { minutes },
        None => Reply::Done,
    };
    while events.send(event).is_ok() {
        event = match commands.recv() {
            Ok(Command::Refresh) => connection.refresh().into(),
            Ok(Command::Action(action)) => connection
                .action(action)
                .map(Reply::Action)
                .unwrap_or_else(Into::into),
            Ok(Command::Service(query)) => connection
                .service_info(query)
                .map(Reply::Service)
                .unwrap_or_else(Into::into),
            _ => break,
        };
    }
}

fn start(make: impl FnOnce(u64) -> Box<dyn Provider> + Send + 'static) -> u64 {
    let id = SERIAL.fetch_add(1, Ordering::Relaxed);
    let (commands, inbox) = mpsc::channel();
    let (out, events) = mpsc::channel();
    *active() = Some(Session {
        id,
        commands,
        events: Some(events),
        phase: Phase::Waiting,
        paused: false,
    });
    thread::spawn(move || run(make(id), out, inbox));
    id
}

#[cfg_attr(not(test), unsafe(no_mangle))]
pub extern "C" fn hoardling_open() -> u64 {
    start(|id| {
        Box::new(fortuneo::cancellable(move || {
            current(&mut active(), id).is_none_or(|session| session.paused)
                || !cfg!(target_os = "android")
        }))
    })
}

#[cfg_attr(not(test), unsafe(no_mangle))]
pub extern "C" fn hoardling_pause(id: u64, paused: bool) {
    if let Some(session) = current(&mut active(), id) {
        session.paused = paused;
    }
}

#[cfg_attr(not(test), unsafe(no_mangle))]
pub extern "C" fn hoardling_close(id: u64) {
    let mut slot = active();
    if current(&mut slot, id).is_some() {
        *slot = None;
    }
}

fn next(id: u64, request: Option<Command>) -> Result<Reply, Failure> {
    let events = {
        let mut slot = active();
        let session = current(&mut slot, id).ok_or(CLOSED)?;
        let required = if request.is_some() {
            Phase::Refresh
        } else {
            Phase::Waiting
        };
        if session.phase != required {
            return Err(CLOSED);
        }
        if request.is_some() && session.paused {
            return Ok(hoardling::engine::ReadError::Unavailable("Refresh paused.").into());
        }
        let events = session.events.take().ok_or(CLOSED)?;
        if let Some(command) = request {
            session.commands.send(command).map_err(|_| CLOSED)?;
        }
        events
    };
    let event = events.recv().map_err(|_| CLOSED)?;
    let mut slot = active();
    let session = current(&mut slot, id).ok_or(CLOSED)?;
    session.phase = match event {
        Reply::Prompt(_) => Phase::Answer,
        _ => Phase::Refresh,
    };
    session.events = Some(events);
    Ok(event)
}

#[cfg_attr(not(test), unsafe(no_mangle))]
pub extern "C" fn hoardling_next(id: u64, refresh: bool) -> *mut c_char {
    receive(id, refresh.then_some(Command::Refresh))
}

#[cfg_attr(not(test), unsafe(no_mangle))]
pub extern "C" fn hoardling_transfer_sources(id: u64) -> *mut c_char {
    receive(id, Some(Command::Service(ServiceQuery::Directory)))
}

#[cfg_attr(not(test), unsafe(no_mangle))]
pub extern "C" fn hoardling_transfer_limits(
    id: u64,
    version: u64,
    source: usize,
    target: usize,
) -> *mut c_char {
    receive(
        id,
        Some(Command::Service(ServiceQuery::Limits {
            version,
            source,
            target,
        })),
    )
}

#[cfg_attr(not(test), unsafe(no_mangle))]
pub extern "C" fn hoardling_card_status(id: u64, account: usize) -> *mut c_char {
    receive(
        id,
        Some(Command::Service(ServiceQuery::CardStatus { account })),
    )
}

#[cfg_attr(not(test), unsafe(no_mangle))]
pub extern "C" fn hoardling_report(id: u64, kind: u8, account: usize) -> *mut c_char {
    let query = match kind {
        0 => ServiceQuery::Cards,
        1 => ServiceQuery::VirtualCards,
        2 => ServiceQuery::VirtualActivity,
        3 => ServiceQuery::Alerts,
        4 => ServiceQuery::Forecast { account },
        5 => ServiceQuery::AccountDetails,
        6 => ServiceQuery::Messages,
        7 => ServiceQuery::Requests,
        _ => {
            return CString::new(serde_json::to_vec(&Reply::stopped(CLOSED)).unwrap())
                .unwrap()
                .into_raw();
        }
    };
    receive(id, Some(Command::Service(query)))
}

/// # Safety
/// A non-null input must point to len readable bytes for this call.
#[cfg_attr(not(test), unsafe(no_mangle))]
pub unsafe extern "C" fn hoardling_action(id: u64, input: *const u8, len: usize) -> *mut c_char {
    if !input.is_null()
        && (1..=14 * 1024 * 1024).contains(&len)
        && let Ok(action) =
            serde_json::from_slice(unsafe { std::slice::from_raw_parts(input, len) })
        && (len <= 16384 || matches!(action, hoardling::engine::Action::Compose { .. }))
    {
        return receive(id, Some(Command::Action(action)));
    }
    encode(Reply::stopped("Invalid request."))
}

fn receive(id: u64, request: Option<Command>) -> *mut c_char {
    let reply = next(id, request).unwrap_or_else(Reply::stopped);
    encode(reply)
}
fn encode(reply: Reply) -> *mut c_char {
    CString::new(serde_json::to_vec(&reply).unwrap())
        .unwrap()
        .into_raw()
}

/// # Safety
/// A non-null input must point to len readable bytes for this call.
#[cfg_attr(not(test), unsafe(no_mangle))]
pub unsafe extern "C" fn hoardling_answer(id: u64, input: *const u8, len: usize) -> bool {
    if input.is_null() || len == 0 {
        return false;
    }
    let Ok(value) = std::str::from_utf8(unsafe { std::slice::from_raw_parts(input, len) }) else {
        return false;
    };
    let mut slot = active();
    let Some(session) = current(&mut slot, id) else {
        return false;
    };
    if session.phase != Phase::Answer {
        return false;
    }
    session.phase = Phase::Waiting;
    session
        .commands
        .send(Command::Answer(Zeroizing::new(value.to_owned())))
        .is_ok()
}

#[cfg(test)]
mod tests;
