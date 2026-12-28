//! Progress and cancellation of long computations (simulation, scenarios, optimization).
//!
//! Every computation is a [`Job`] with its own id, its own cancellation and its own counter (#107). The job of the
//! running computation is attached to the thread that called it; [`par_map`], [`tick`] and [`cancelled`] act on it.
//! Without a job (for example when measuring the computing time) there is neither cancellation nor a counter (#104).
//! Runs are counted (one run = one return path through the plan).

use rayon::prelude::*;
use serde::Serialize;
use std::cell::RefCell;
use std::marker::PhantomData;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex};

/// Message by which the user interface recognizes a cancellation.
pub const CANCELLED: &str = "Cancelled";

/// Id of a computation. The user interface can choose it itself and pass it at the start; otherwise the engine assigns one.
pub type JobId = u64;

struct State {
    id: JobId,
    active: AtomicBool,
    cancel: AtomicBool,
    done: AtomicU64,
    total: AtomicU64,
}

impl State {
    fn progress(&self) -> Progress {
        Progress {
            id: self.id,
            active: self.active.load(Relaxed),
            cancelled: self.cancel.load(Relaxed),
            done: self.done.load(Relaxed),
            total: self.total.load(Relaxed),
        }
    }
}

/// Ids not assigned by a person or the user interface count up from 1; the user interface uses large numbers.
static NEXT: AtomicU64 = AtomicU64::new(1);
/// Running jobs and the one finished last (for the last query of the status).
static JOBS: Mutex<Vec<Arc<State>>> = Mutex::new(Vec::new());

thread_local! {
    static CURRENT: RefCell<Option<Arc<State>>> = const { RefCell::new(None) };
}

fn jobs() -> std::sync::MutexGuard<'static, Vec<Arc<State>>> {
    JOBS.lock().unwrap_or_else(|e| e.into_inner())
}

fn current() -> Option<Arc<State>> {
    CURRENT.with(|c| c.borrow().clone())
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    pub id: JobId,
    pub active: bool,
    pub cancelled: bool,
    pub done: u64,
    /// Estimated total number of runs (only rough for the optimization).
    pub total: u64,
}

/// Finishes the computation when leaving the scope, also on errors. The job belongs to the thread that
/// started it (hence not `Send`).
pub struct Job {
    state: Arc<State>,
    previous: Option<Arc<State>>,
    _same_thread: PhantomData<*const ()>,
}

impl Job {
    pub fn id(&self) -> JobId {
        self.state.id
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        self.state.active.store(false, Relaxed);
        let previous = self.previous.take();
        CURRENT.with(|c| *c.borrow_mut() = previous);
    }
}

/// Starts a computation with `total` estimated runs and its own id.
pub fn start(total: u64) -> Job {
    start_as(None, total)
}

/// Like [`start`], with an id chosen by the user interface. A still running computation with the same id
/// stays untouched; the new one then gets an id of its own.
pub fn start_as(id: Option<JobId>, total: u64) -> Job {
    let mut list = jobs();
    list.retain(|j| j.active.load(Relaxed));
    let id = match id {
        Some(id) if !list.iter().any(|j| j.id == id) => id,
        _ => NEXT.fetch_add(1, Relaxed),
    };
    let state = Arc::new(State {
        id,
        active: AtomicBool::new(true),
        cancel: AtomicBool::new(false),
        done: AtomicU64::new(0),
        total: AtomicU64::new(total),
    });
    list.push(state.clone());
    drop(list);
    let previous = CURRENT.with(|c| c.borrow_mut().replace(state.clone()));
    Job {
        state,
        previous,
        _same_thread: PhantomData,
    }
}

pub fn set_total(n: u64) {
    if let Some(j) = current() {
        j.total.store(n, Relaxed);
    }
}

pub fn add_total(n: u64) {
    if let Some(j) = current() {
        j.total.fetch_add(n, Relaxed);
    }
}

pub fn tick(n: u64) {
    if let Some(j) = current() {
        let done = j.done.fetch_add(n, Relaxed) + n;
        report(done, j.total.load(Relaxed));
    }
}

/// #498: In the browser nobody can ask for the status during a computation, so every step is passed to the page.
#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
#[path = "progress/browser.rs"]
mod page;
#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
pub use page::prepare;
#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
use page::report;
#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
fn report(_done: u64, _total: u64) {}

/// `f(0..n)` in parallel for the work before the first run (return paths), which is not counted as progress. #498: In
/// the browser the page is told how far it is.
#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
pub fn prepare<T: Send>(n: usize, f: impl Fn(usize) -> T + Sync + Send) -> Vec<T> {
    (0..n).into_par_iter().map(f).collect()
}

/// Requests the cancellation of all running computations (only has an effect while one is running).
pub fn cancel() {
    for j in jobs().iter().filter(|j| j.active.load(Relaxed)) {
        j.cancel.store(true, Relaxed);
    }
}

/// Requests the cancellation of the computation with this id; other computations continue. `false` if no
/// computation with this id is running.
pub fn cancel_job(id: JobId) -> bool {
    match jobs().iter().find(|j| j.id == id && j.active.load(Relaxed)) {
        Some(j) => {
            j.cancel.store(true, Relaxed);
            true
        }
        None => false,
    }
}

/// Has a cancellation been requested for this thread's computation? Never without a job or after its end (#104).
pub fn cancelled() -> bool {
    current().is_some_and(|j| j.active.load(Relaxed) && j.cancel.load(Relaxed))
}

/// Status of the computation started last (running or finished).
pub fn snapshot() -> Progress {
    jobs().last().map_or(
        Progress {
            id: 0,
            active: false,
            cancelled: false,
            done: 0,
            total: 0,
        },
        |j| j.progress(),
    )
}

/// Status of the computation with this id; unknown or not yet started: not active, zero.
pub fn snapshot_of(id: JobId) -> Progress {
    jobs().iter().find(|j| j.id == id).map_or(
        Progress {
            id,
            active: false,
            cancelled: false,
            done: 0,
            total: 0,
        },
        |j| j.progress(),
    )
}

/// `f(0..n)` in parallel, in blocks: after every block the progress is counted and a cancellation
/// checked. After a cancellation the result is incomplete; the caller checks [`cancelled`].
pub fn par_map<T, F>(n: usize, f: F) -> Vec<T>
where
    T: Send,
    F: Fn(usize) -> T + Sync + Send,
{
    let chunk = (n / 100).max(rayon::current_num_threads() * 4).max(1);
    let mut out = Vec::with_capacity(n);
    let mut from = 0;
    while from < n {
        if cancelled() {
            break;
        }
        let to = (from + chunk).min(n);
        out.extend((from..to).into_par_iter().map(&f).collect::<Vec<_>>());
        tick((to - from) as u64);
        from = to;
    }
    out
}

#[cfg(test)]
mod tests;
