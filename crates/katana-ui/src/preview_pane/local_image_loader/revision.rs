use super::watcher::WatchEvent;
use super::{LocalImageLoader, watcher};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::Ordering;

impl LocalImageLoader {
    pub(crate) fn reset(&self) {
        self.reset_generation();
        if !self.clear_pending_and_cache() || !self.clear_watch_registrations() {
            return;
        }
        self.clear_repaint_and_revisions();
    }

    fn reset_generation(&self) {
        self.inner.generation.fetch_add(1, Ordering::AcqRel);
        self.inner
            .invalidation_overflow
            .store(false, Ordering::Release);
        watcher::coordinator().clear(Arc::downgrade(&self.inner));
    }

    fn clear_pending_and_cache(&self) -> bool {
        let Some(mut pending) = self.inner.access(&self.inner.pending) else {
            return false;
        };
        pending.clear();
        drop(pending);
        let Some(mut cache) = self.inner.access(&self.inner.cache) else {
            return false;
        };
        cache.ready.clear();
        cache.textures.clear();
        cache.active_images.clear();
        cache.active_textures.clear();
        cache.bytes = 0;
        true
    }

    fn clear_watch_registrations(&self) -> bool {
        let Some(mut paths) = self.inner.access(&self.inner.watched_paths) else {
            return false;
        };
        paths.clear();
        drop(paths);
        let Some(mut pending) = self.inner.access(&self.inner.watch_pending) else {
            return false;
        };
        pending.clear();
        true
    }

    fn clear_repaint_and_revisions(&self) {
        let Some(mut deferred_results) = self.inner.access(&self.inner.deferred_watch_results)
        else {
            return;
        };
        deferred_results.clear();
        drop(deferred_results);
        let Some(mut errors) = self.inner.access(&self.inner.watch_errors) else {
            return;
        };
        errors.clear();
        drop(errors);
        let Some(mut context) = self.inner.access(&self.inner.repaint_context) else {
            return;
        };
        *context = None;
        drop(context);
        let Some(mut revisions) = self.inner.access(&self.inner.path_revisions) else {
            return;
        };
        revisions.clear();
    }

    pub(super) fn ensure_watched(&self, path: &Path) -> Result<bool, String> {
        let paths = self
            .inner
            .access(&self.inner.watched_paths)
            .ok_or_else(|| "image watcher unavailable".to_owned())?;
        if paths.contains(path) {
            return Ok(true);
        }
        drop(paths);
        let mut pending = self
            .inner
            .access(&self.inner.watch_pending)
            .ok_or_else(|| "image watcher unavailable".to_owned())?;
        if pending.contains(path) {
            return Ok(false);
        }
        pending.insert(path.to_path_buf());
        drop(pending);
        watcher::coordinator()
            .request(
                Arc::downgrade(&self.inner),
                path.to_path_buf(),
                self.generation(),
            )
            .inspect_err(|_| self.clear_watch_pending(path))
            .map(|_| false)
    }

    fn clear_watch_pending(&self, path: &Path) {
        let Some(mut pending) = self.inner.access(&self.inner.watch_pending) else {
            return;
        };
        pending.remove(path);
    }

    pub(super) fn poll_invalidations(&self) -> bool {
        let Some(rx) = self.inner.access(&self.inner.invalidation_rx) else {
            return false;
        };
        let mut changed = self
            .inner
            .invalidation_overflow
            .swap(false, Ordering::AcqRel);
        if changed {
            self.invalidate_overflowed_paths();
        }
        while let Ok(event) = rx.try_recv() {
            changed |= self.process_watch_event(event);
        }
        changed |= self.apply_deferred_watch_results();
        changed
    }

    fn process_watch_event(&self, event: WatchEvent) -> bool {
        match event {
            WatchEvent::Registered(path, generation) => {
                if generation == self.generation() {
                    self.register_watched(path);
                }
            }
            WatchEvent::Changed(path, generation) | WatchEvent::Overflow(path, generation) => {
                if generation != self.generation() {
                    return false;
                }
                self.invalidate_path(&path);
            }
            WatchEvent::Failed(path, error, generation) => {
                if generation != self.generation() {
                    return false;
                }
                self.clear_watch_state(&path);
                self.store_watch_error(path.clone(), error, generation);
                self.schedule_watch_retry(path, generation);
            }
        }
        true
    }

    pub(super) fn register_watched(&self, path: PathBuf) {
        let had_error = self
            .inner
            .access(&self.inner.watch_errors)
            .is_some_and(|mut errors| errors.remove(&path).is_some());
        if had_error {
            self.invalidate_path(&path);
        }
        let Some(mut pending) = self.inner.access(&self.inner.watch_pending) else {
            return;
        };
        pending.remove(&path);
        let Some(mut watched) = self.inner.access(&self.inner.watched_paths) else {
            return;
        };
        watched.insert(path.clone());
        drop(watched);
        drop(pending);
    }

    pub(super) fn store_watch_error(&self, path: PathBuf, error: String, generation: u64) {
        let Some(mut errors) = self.inner.access(&self.inner.watch_errors) else {
            return;
        };
        if self.generation() == generation {
            if let Some(failure) = errors.get_mut(&path) {
                failure.error = error;
                failure.generation = generation;
            } else {
                errors.insert(path, super::retry::WatchFailure::new(error, generation));
            }
        }
    }
}
