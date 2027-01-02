//! Reads a step's output as fast as the engine delivers it (record task-6.6
//! D-28, D-29). The engine keeps a short queue and drops the newest lines when
//! that is full, so the queue is emptied on a thread of its own, which keeps
//! the newest lines; the UI takes them over at its own pace.

use std::future::poll_fn;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::task::{Poll, Waker};
use std::thread;

use vfa_engine::engine::operations::OutputStream;

use super::tail::{Line, Newest, Stream};

/// The most lines read before the UI is told.
const BATCH_LINES: u64 = 1024;

#[derive(Default)]
struct State {
    newest: Newest,
    /// The output has ended: what is here is the last of it.
    ended: bool,
    /// Nobody takes the lines any more.
    abandoned: bool,
    waker: Option<Waker>,
}

type Shared = Arc<Mutex<State>>;

fn lock(state: &Shared) -> MutexGuard<'_, State> {
    // Nothing panics while it holds the lock halfway through a change.
    state.lock().unwrap_or_else(PoisonError::into_inner)
}

fn change(state: &Shared, change: impl FnOnce(&mut State)) {
    let waker = {
        let mut state = lock(state);
        change(&mut state);
        state.waker.take()
    };
    if let Some(waker) = waker {
        waker.wake();
    }
}

pub struct Drain(Shared);

impl Drain {
    pub fn new(stream: Stream, mut records: OutputStream) -> Self {
        let shared = Shared::default();
        let state = Arc::clone(&shared);
        let spawned = thread::Builder::new()
            .name("vfa-step-output".into())
            .spawn(move || {
                while let Some(first) = records.blocking_recv() {
                    // All that is queued, before anybody is told.
                    let mut newest = Newest::default();
                    let mut next = Some(first);
                    while let Some(record) = next {
                        newest.push(Line {
                            stream,
                            text: record.text().to_string(),
                            truncated: record.truncated,
                        });
                        // The engine counts what it holds against its bound.
                        drop(record);
                        next = (newest.taken() < BATCH_LINES)
                            .then(|| records.try_recv().ok())
                            .flatten();
                    }
                    if lock(&state).abandoned {
                        break;
                    }
                    change(&state, |state| state.newest.join(newest));
                }
                change(&state, |state| state.ended = true);
            });
        if let Err(error) = spawned {
            change(&shared, |state| {
                state.newest.push(Line {
                    stream,
                    text: format!("(the Desktop cannot read this output: {error})"),
                    truncated: false,
                });
                state.ended = true;
            });
        }
        Self(shared)
    }

    /// The newest lines since the last call, as the engine delivered them;
    /// waits for one. `None` after the last.
    pub async fn next(&mut self) -> Option<Newest> {
        poll_fn(|context| {
            let mut state = lock(&self.0);
            if !state.newest.is_empty() {
                return Poll::Ready(Some(std::mem::take(&mut state.newest)));
            }
            if state.ended {
                return Poll::Ready(None);
            }
            state.waker = Some(context.waker().clone());
            Poll::Pending
        })
        .await
    }
}

impl Drop for Drain {
    fn drop(&mut self) {
        lock(&self.0).abandoned = true;
    }
}
