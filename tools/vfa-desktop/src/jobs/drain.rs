//! Reads a step's output as fast as the engine delivers it (record task-6.6
//! D-28, D-29). The engine keeps a short queue and drops the newest lines when
//! that is full, so the queue is emptied on a thread of its own, which keeps
//! the newest lines; the UI takes them over at its own pace.

use std::future::poll_fn;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::task::{Poll, Waker};
use std::thread;

use vfa_engine::engine::operations::{OutputStream, ProcessStreams};

use super::tail::{Line, Newest, Stream};

/// The most lines of one stream read at a time.
const BATCH_LINES: usize = 64;

#[derive(Default)]
struct State {
    newest: Newest,
    /// How many streams have not ended.
    open: usize,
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

/// Empty one stream into the shared lines, on a thread of its own.
fn empty(stream: Stream, mut records: OutputStream, state: Shared) {
    let shared = Arc::clone(&state);
    let spawned = thread::Builder::new()
        .name("vfa-step-output".into())
        .spawn(move || {
            while let Some(first) = records.blocking_recv() {
                // What is queued, before anybody is told. Few lines at a
                // time, so the two streams keep the order they came in.
                let mut lines = Vec::new();
                let mut next = Some(first);
                while let Some(record) = next {
                    lines.push(Line {
                        stream,
                        text: record.text().to_string(),
                        truncated: record.truncated,
                    });
                    // The engine counts what it holds against its bound.
                    drop(record);
                    next = (lines.len() < BATCH_LINES)
                        .then(|| records.try_recv().ok())
                        .flatten();
                }
                if lock(&state).abandoned {
                    break;
                }
                change(&state, |state| {
                    for line in lines {
                        state.newest.push(line);
                    }
                });
            }
            change(&state, |state| state.open -= 1);
        });
    if let Err(error) = spawned {
        change(&shared, |state| {
            state.newest.push(Line {
                stream,
                text: format!("(the Desktop cannot read this output: {error})"),
                truncated: false,
            });
            state.open -= 1;
        });
    }
}

/// Both streams of one step, about in the order their lines came: they are
/// two pipes, so nobody knows the exact one.
pub struct Drain(Shared);

impl Drain {
    pub fn new((out, err): ProcessStreams) -> Self {
        let shared = Arc::new(Mutex::new(State {
            open: 2,
            ..State::default()
        }));
        empty(Stream::Out, out, Arc::clone(&shared));
        empty(Stream::Err, err, Arc::clone(&shared));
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
            if state.open == 0 {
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
