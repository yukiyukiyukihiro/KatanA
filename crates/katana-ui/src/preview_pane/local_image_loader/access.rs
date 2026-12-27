use super::Inner;
use std::sync::{Mutex, MutexGuard};

impl Inner {
    /* WHY: 部分的に更新された状態で処理を続けると、監視や読込の完了を永久に待つ恐れがある。 */
    pub(super) fn access<'a, T>(&self, state: &'a Mutex<T>) -> Option<MutexGuard<'a, T>> {
        if self.failed.get().is_some() {
            return None;
        }
        match state.lock() {
            Ok(guard) => Some(guard),
            Err(error) => {
                self.failed.get_or_init(|| {
                    tracing::error!(%error, state=std::any::type_name::<T>(), "Local image loader state unavailable");
                    format!("image loader unavailable: {error}")
                });
                None
            }
        }
    }

    pub(super) fn checked<T>(&self, failure: fn(String) -> T, request: impl FnOnce() -> T) -> T {
        if let Some(reason) = self.failed.get() {
            return failure(reason.clone());
        }
        let result = request();
        match self.failed.get() {
            Some(reason) => failure(reason.clone()),
            None => result,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{LocalImageLoader, LocalImageStatus, LocalTextureStatus, egui};
    use std::path::Path;

    #[test]
    fn poisoned_cache_fails_current_and_following_requests_only_for_its_owner() {
        let loader = LocalImageLoader::default();
        let worker = loader.clone();
        let crashed = std::thread::spawn(move || {
            let _guard = worker.inner.cache.lock().expect("healthy cache");
            panic!("interrupted while updating cache");
        });
        assert!(crashed.join().is_err());
        let path = Path::new("unread.png");
        let background = egui::Color32::default();
        let LocalImageStatus::Failed(error) = loader.request(path, background) else {
            panic!("a broken image loader must not remain pending");
        };
        assert!(error.contains("image loader unavailable"));
        let status = loader.texture(&egui::Context::default(), path, background, 0);
        assert!(matches!(status,LocalTextureStatus::Failed(reason) if reason==error));
        let independent = LocalImageLoader::default();
        assert!(independent.inner.access(&independent.inner.cache).is_some());
    }
}
