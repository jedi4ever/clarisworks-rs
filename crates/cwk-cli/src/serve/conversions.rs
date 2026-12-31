//! Conversions on demand: cached by (path, mtime, size, step), at most a few at once, each
//! waited for at most a time budget, panics turned into a failed step.

use super::cache::ByteLru;
use super::convert::{Step, StepOutput};
use std::collections::HashMap;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, UNIX_EPOCH};

/// Turns a document and a step into output (normally [`super::convert::convert`]).
pub type Converter = dyn Fn(&Path, Step) -> StepOutput + Send + Sync;

/// One version of one document and one step.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Key {
    path: PathBuf,
    modified_ns: u128,
    size: u64,
    step: Step,
}

#[derive(Default)]
struct Pending {
    result: Mutex<Option<Arc<StepOutput>>>,
    ready: Condvar,
}

struct Shared {
    cache: Mutex<ByteLru<Key, StepOutput>>,
    running: Mutex<HashMap<Key, Arc<Pending>>>,
}

/// The cache plus the conversions running now.
pub struct Conversions {
    shared: Arc<Shared>,
    converter: Arc<Converter>,
    budget: Duration,
    max_running: usize,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Conversions {
    /// `cache_bytes` of results; a request waits `budget` at most; `max_running` at once.
    #[must_use]
    pub fn new(converter: Arc<Converter>, cache_bytes: usize, budget: Duration, max_running: usize) -> Self {
        let shared = Shared {
            cache: Mutex::new(ByteLru::new(cache_bytes)),
            running: Mutex::new(HashMap::new()),
        };
        Conversions {
            shared: Arc::new(shared),
            converter,
            budget,
            max_running: max_running.max(1),
        }
    }

    /// The output of `step` for `path` (a canonical path inside the root).
    #[must_use]
    pub fn get(&self, path: &Path, step: Step) -> Arc<StepOutput> {
        let Some(key) = key_for(path, step) else {
            return Arc::new(StepOutput::failure("cannot read the file"));
        };
        if let Some(hit) = lock(&self.shared.cache).get(&key) {
            return hit;
        }
        let pending = {
            let mut running = lock(&self.shared.running);
            if let Some(pending) = running.get(&key) {
                Arc::clone(pending)
            } else if running.len() >= self.max_running {
                return Arc::new(StepOutput::failure(format!(
                    "busy: {} conversions are running; reload the page in a moment",
                    running.len()
                )));
            } else {
                let pending = Arc::new(Pending::default());
                running.insert(key.clone(), Arc::clone(&pending));
                self.start(key, Arc::clone(&pending));
                pending
            }
        };
        let guard = lock(&pending.result);
        let (guard, _) = pending
            .ready
            .wait_timeout_while(guard, self.budget, |result| result.is_none())
            .unwrap_or_else(PoisonError::into_inner);
        guard.clone().unwrap_or_else(|| {
            Arc::new(StepOutput::failure(format!(
                "still converting after {} s; it keeps running and is cached when done, reload later",
                self.budget.as_secs_f32()
            )))
        })
    }

    fn start(&self, key: Key, pending: Arc<Pending>) {
        let shared = Arc::clone(&self.shared);
        let converter = Arc::clone(&self.converter);
        std::thread::spawn(move || {
            let output = catch_unwind(AssertUnwindSafe(|| converter(&key.path, key.step)))
                .unwrap_or_else(|payload| StepOutput::failure(panic_message(payload.as_ref())));
            let output = Arc::new(output);
            lock(&shared.cache).insert(key.clone(), Arc::clone(&output), output.bytes());
            lock(&shared.running).remove(&key);
            *lock(&pending.result) = Some(output);
            pending.ready.notify_all();
        });
    }

    /// Bytes held by the cache.
    #[cfg(test)]
    #[must_use]
    pub fn cached_bytes(&self) -> usize {
        lock(&self.shared.cache).used_bytes()
    }
}

fn key_for(path: &Path, step: Step) -> Option<Key> {
    let (modified_ns, size) = file_version(path)?;
    Some(Key {
        path: path.to_path_buf(),
        modified_ns,
        size,
        step,
    })
}

/// The file's modification time (ns since the epoch) and size: a changed file is a new key.
pub fn file_version(path: &Path) -> Option<(u128, u64)> {
    let metadata = std::fs::metadata(path).ok()?;
    let modified = metadata.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
    Some((modified.as_nanos(), metadata.len()))
}

fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    let detail = payload
        .downcast_ref::<&str>()
        .map(ToString::to_string)
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_default();
    format!("the conversion panicked (caught): {detail}")
}

#[cfg(test)]
#[path = "conversions_test.rs"]
mod tests;
