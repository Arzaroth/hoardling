use crate::wire::Reply;
use hoardling::{Failure, provider::Provider};
use std::{
    sync::mpsc::{Sender, channel},
    thread,
};

const GONE: Failure = "The bank connection stopped unexpectedly.";

#[derive(Clone)]
pub struct Worker(Sender<Sender<Reply>>);

impl Worker {
    pub fn start(mut provider: impl Provider + Send + 'static) -> Result<Self, Failure> {
        let (requests, inbox) = channel::<Sender<Reply>>();
        let (ready, connected) = channel();
        thread::spawn(move || {
            let mut connection = match provider.connect(&mut |_| Err("Sign-in was cancelled.")) {
                Ok(connection) => connection,
                Err(failure) => {
                    let _ = ready.send(Err(failure));
                    return;
                }
            };
            let _ = ready.send(Ok(()));
            for reply in inbox {
                let _ = reply.send(connection.refresh().into());
            }
        });
        connected.recv().unwrap_or(Err(GONE))?;
        Ok(Self(requests))
    }

    pub fn refresh(&self) -> Reply {
        let (reply, answer) = channel();
        let _ = self.0.send(reply);
        answer.recv().unwrap_or(Reply::stopped(GONE))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hoardling::{
        engine::Connection,
        provider::{Ask, Info, Options, Question},
    };

    struct Failing(bool);

    impl Provider for Failing {
        fn info(&self) -> &'static Info {
            unreachable!()
        }
        fn connect(&mut self, ask: &mut Ask<'_>) -> Result<Connection<'_>, Failure> {
            if self.0 {
                ask(Question::Hidden("Password: "))?;
            }
            Ok(Connection::new("failing", |_| panic!("synthetic crash")))
        }
        fn probe(&mut self, _: Options, _: &mut Ask<'_>) -> Result<usize, Failure> {
            unreachable!()
        }
    }

    #[test]
    fn a_provider_that_needs_input_cannot_connect_yet() {
        assert_eq!(
            Worker::start(Failing(true)).err(),
            Some("Sign-in was cancelled.")
        );
    }

    #[test]
    fn a_crashed_reader_reports_a_stopped_connection() {
        let worker = Worker::start(Failing(false)).unwrap();
        for _ in 0..2 {
            let reply = serde_json::to_value(worker.refresh()).unwrap();
            assert_eq!(reply["error"]["kind"], "stopped");
            assert_eq!(reply["error"]["message"], GONE);
        }
    }
}
