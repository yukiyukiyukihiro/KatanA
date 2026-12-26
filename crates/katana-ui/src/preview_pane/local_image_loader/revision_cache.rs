use super::LocalImageLoader;
use std::path::Path;

impl LocalImageLoader {
    pub(super) fn invalidate_path(&self, path: &Path) {
        let Some(mut paths) = self.inner.access(&self.inner.watched_paths) else {
            return;
        };
        paths.remove(path);
        drop(paths);
        let Some(mut revisions) = self.inner.access(&self.inner.path_revisions) else {
            return;
        };
        let revision = revisions.entry(path.to_path_buf()).or_default();
        *revision = revision.wrapping_add(1);
        drop(revisions);
        let Some(mut pending) = self.inner.access(&self.inner.pending) else {
            return;
        };
        pending.retain(|key| key.path != path);
        drop(pending);
        self.invalidate_cached_path(path);
    }

    fn invalidate_cached_path(&self, path: &Path) {
        let Some(mut cache) = self.inner.access(&self.inner.cache) else {
            return;
        };
        cache.ready.retain(|key, _| key.path != path);
        cache.textures.retain(|key, _| key.path != path);
        cache.active_images.retain(|key, _| key.path != path);
        cache.active_textures.retain(|key, _| key.path != path);
        cache.bytes = cache.ready.values().map(result_bytes).sum();
    }
}

fn result_bytes(image: &super::decode_retry::CachedResult) -> usize {
    image
        .as_ref()
        .map_or(0, |image| std::mem::size_of_val(image.pixels()))
}
