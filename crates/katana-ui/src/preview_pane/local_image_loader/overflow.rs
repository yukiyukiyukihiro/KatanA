use super::LocalImageLoader;

impl LocalImageLoader {
    pub(super) fn invalidate_overflowed_paths(&self) {
        let paths = self
            .inner
            .access(&self.inner.watched_paths)
            .map(|paths| paths.iter().cloned().collect::<Vec<_>>())
            .unwrap_or_default();
        let mut paths = paths;
        let Some(mut pending) = self.inner.access(&self.inner.watch_pending) else {
            return;
        };
        paths.extend(pending.drain());
        drop(pending);
        for path in paths {
            self.invalidate_path(&path);
        }
    }

    pub(super) fn apply_deferred_watch_results(&self) -> bool {
        let results = self
            .inner
            .access(&self.inner.deferred_watch_results)
            .map(|mut errors| std::mem::take(&mut *errors))
            .unwrap_or_default();
        let mut changed = false;
        for (path, (generation, result)) in results {
            if self.generation() != generation {
                continue;
            }
            match result {
                Ok(()) => self.register_watched(path),
                Err(error) => {
                    self.invalidate_path(&path);
                    self.clear_watch_state(&path);
                    self.store_watch_error(path.clone(), error, generation);
                    self.schedule_watch_retry(path, generation);
                }
            }
            changed = true;
        }
        changed
    }
}
