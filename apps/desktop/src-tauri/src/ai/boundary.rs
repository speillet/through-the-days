//! The request in progress: one at a time, with a timeout, and cancellable from the interface.
//!
//! The transport runs on its own thread while the command waits for the first of its answer,
//! the person's cancellation or the timeout. A cancelled or timed-out request returns at once;
//! its answer, if one still arrives, is dropped unread, so nothing from it is ever applied.

use super::http::{Failure, Request, Response, Transport};
use std::{
    sync::{
        Arc, Mutex, MutexGuard, PoisonError,
        atomic::{AtomicU64, Ordering},
        mpsc,
    },
    thread,
    time::Duration,
};

/// Extra time past the transport's own timeout before the boundary gives up waiting.
const GRACE: Duration = Duration::from_secs(2);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Answered(Response),
    Unreachable,
    TimedOut,
    Cancelled,
}

enum Event {
    Done(Result<Response, Failure>),
    Cancelled,
}

#[derive(Default)]
pub struct Requests {
    /// The request in progress and the channel that cancels it.
    active: Mutex<Option<(u64, mpsc::Sender<Event>)>>,
    next: AtomicU64,
}

impl Requests {
    fn active(&self) -> MutexGuard<'_, Option<(u64, mpsc::Sender<Event>)>> {
        self.active.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Sends `request` and waits for its outcome. A request already in progress is cancelled:
    /// only the newest one can still apply its result.
    pub fn run(&self, transport: Arc<dyn Transport>, request: Request) -> Outcome {
        let wait = request.timeout + GRACE;
        let (sender, receiver) = mpsc::channel();
        let id = self.next.fetch_add(1, Ordering::Relaxed);
        if let Some((_, earlier)) = self.active().replace((id, sender.clone())) {
            let _ = earlier.send(Event::Cancelled);
        }
        let spawned = thread::Builder::new()
            .name("ai-request".into())
            .spawn(move || {
                let result = transport.send(&request);
                let _ = sender.send(Event::Done(result));
            });
        let outcome = match spawned {
            Err(_) => Outcome::Unreachable,
            Ok(_) => match receiver.recv_timeout(wait) {
                Ok(Event::Done(Ok(response))) => Outcome::Answered(response),
                Ok(Event::Done(Err(Failure::Unreachable)))
                | Err(mpsc::RecvTimeoutError::Disconnected) => Outcome::Unreachable,
                Ok(Event::Done(Err(Failure::TimedOut))) | Err(mpsc::RecvTimeoutError::Timeout) => {
                    Outcome::TimedOut
                }
                Ok(Event::Cancelled) => Outcome::Cancelled,
            },
        };
        let mut active = self.active();
        if active.as_ref().is_some_and(|(current, _)| *current == id) {
            *active = None;
        }
        outcome
    }

    /// Cancels the request in progress, if any.
    pub fn cancel(&self) {
        if let Some((_, sender)) = self.active().take() {
            let _ = sender.send(Event::Cancelled);
        }
    }
}
