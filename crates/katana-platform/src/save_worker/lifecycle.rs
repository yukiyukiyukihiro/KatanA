use super::types::{SaveTask, SaveWorker, State};
use std::sync::{Arc, Condvar, Mutex};

impl SaveWorker {
    pub fn new(name: &str) -> Self {
        let state = Arc::new((Mutex::new(State::default()), Condvar::new()));
        let worker_state = Arc::clone(&state);
        let thread = std::thread::Builder::new()
            .name(name.to_string())
            .spawn(move || Self::run_queue(&worker_state))
            .unwrap_or_else(|error| panic!("failed to start save worker: {error}"));
        Self {
            state,
            thread: Some(thread),
        }
    }

    fn worker_guard<T>(guard: std::sync::LockResult<T>, wake: &Condvar) -> Option<T> {
        match guard {
            Ok(state) => Some(state),
            Err(error) => {
                /* WHY: flushの待機側にも破損を通知し、完了していない保存を成功と扱わせない。 */
                tracing::error!(%error, "Save worker lock poisoned");
                wake.notify_all();
                None
            }
        }
    }

    fn take_task(shared: &(Mutex<State>, Condvar)) -> Option<(String, SaveTask)> {
        let (lock, wake) = shared;
        let mut state = Self::worker_guard(lock.lock(), wake)?;
        while state.pending.is_empty() && !state.stopping {
            state = Self::worker_guard(wake.wait(state), wake)?;
        }
        let (key, task) = state.pending.pop_front()?;
        state.running = true;
        state.running_keys = vec![key.clone()];
        Some((key, task))
    }

    fn run_queue(worker_state: &(Mutex<State>, Condvar)) {
        while let Some((key, task)) = Self::take_task(worker_state) {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(task))
                .unwrap_or_else(|_| Err(anyhow::anyhow!("queued operation panicked")));
            let (lock, wake) = worker_state;
            let Some(mut state) = Self::worker_guard(lock.lock(), wake) else {
                return;
            };
            match result {
                Ok(()) => {
                    state.error.remove(&key);
                    state.notified_errors.remove(&key);
                }
                Err(error) => {
                    state.notified_errors.remove(&key);
                    state.error.insert(key, error.to_string());
                }
            }
            state.running = false;
            state.running_keys.clear();
            wake.notify_all();
        }
    }
}

impl Drop for SaveWorker {
    fn drop(&mut self) {
        let (lock, wake) = &*self.state;
        let mut state = match lock.lock() {
            Ok(state) => state,
            Err(poisoned) => poisoned.into_inner(),
        };
        state.stopping = true;
        wake.notify_all();
        drop(state);
        if let Some(thread) = self.thread.take()
            && let Err(cause) = thread.join()
        {
            tracing::error!(?cause, "Save worker terminated unexpectedly");
        }
    }
}

#[cfg(test)]
mod regression_tests {
    use super::*;

    #[test]
    fn drop_joins_panicked_worker_without_propagating_failure() {
        let state = Arc::new((Mutex::new(State::default()), Condvar::new()));
        let worker_state = Arc::clone(&state);
        let thread = std::thread::spawn(move || {
            let (lock, wake) = &*worker_state;
            let guard = lock.lock().expect("worker lock");
            let stopped = wake
                .wait_while(guard, |state| !state.stopping)
                .expect("shutdown");
            drop(stopped);
            panic!("worker failure during shutdown");
        });
        let worker = SaveWorker {
            state: Arc::clone(&state),
            thread: Some(thread),
        };

        drop(worker);
        assert!(state.0.lock().expect("shutdown state").stopping);
        assert_eq!(Arc::strong_count(&state), 1);
    }
}
