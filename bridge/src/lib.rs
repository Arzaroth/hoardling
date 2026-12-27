mod demo;
pub mod live;
mod wire;
mod worker;

use demo::{Demo, Outcome};
use hoardling::{engine::ReadError, provider::Provider};
use serde::Deserialize;
use std::{
    collections::HashMap,
    ffi::{CStr, CString, c_char},
    sync::{LazyLock, Mutex, MutexGuard, PoisonError},
};
use wire::Reply;
use worker::Worker;

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
enum Request {
    Accounts,
    Connect { id: String },
    Refresh { id: String },
    Disconnect { id: String },
    DemoNext { outcome: Outcome },
}

static WORKERS: LazyLock<Mutex<HashMap<String, Worker>>> = LazyLock::new(Mutex::default);

fn workers() -> MutexGuard<'static, HashMap<String, Worker>> {
    WORKERS.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn handle(request: &str) -> String {
    let reply = match serde_json::from_str(request) {
        Ok(request) => dispatch(request),
        Err(_) => Reply::stopped("Unknown request."),
    };
    serde_json::to_string(&reply).expect("replies contain only strings and integers")
}

fn dispatch(request: Request) -> Reply {
    match request {
        Request::Accounts => Reply::Accounts(
            demo::PROVIDERS
                .iter()
                .map(|provider| provider.info().into())
                .collect(),
        ),
        Request::Connect { id } => {
            let Some(provider) = demo::PROVIDERS.iter().find(|p| p.info().id == id) else {
                return Reply::stopped("Unknown account.");
            };
            workers().remove(&id);
            match Worker::start(Demo::clone(provider)) {
                Ok(worker) => {
                    workers().insert(id, worker);
                    Reply::Done
                }
                Err(message) => Reply::stopped(message),
            }
        }
        Request::Refresh { id } => {
            let worker = workers().get(&id).cloned();
            worker.map_or_else(
                || ReadError::SignInRequired.into(),
                |worker| worker.refresh(),
            )
        }
        Request::Disconnect { id } => {
            workers().remove(&id);
            Reply::Done
        }
        Request::DemoNext { outcome } => {
            demo::set_next(outcome);
            Reply::Done
        }
    }
}

/// # Safety
/// `request` must be null or point to a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hoardling_call(request: *const c_char) -> *mut c_char {
    let request = if request.is_null() {
        ""
    } else {
        unsafe { CStr::from_ptr(request) }.to_str().unwrap_or("")
    };
    CString::new(handle(request))
        .expect("JSON escapes NUL")
        .into_raw()
}

/// # Safety
/// `reply` must be null or come from `hoardling_call`, `hoardling_next` `hoardling_transfer_sources`, `hoardling_card_status` or `hoardling_transfer_limits`, and be freed once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hoardling_free(reply: *mut c_char) {
    if !reply.is_null() {
        drop(unsafe { CString::from_raw(reply) });
    }
}
