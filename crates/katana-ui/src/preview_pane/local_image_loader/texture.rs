use super::{LocalImageLoader, LocalImageStatus, LocalTextureStatus, RequestKey, egui};
use std::path::Path;
use std::sync::atomic::Ordering;

impl LocalImageLoader {
    pub(crate) fn set_repaint_context(&self, context: &egui::Context) {
        let Some(mut repaint_context) = self.inner.access(&self.inner.repaint_context) else {
            return;
        };
        *repaint_context = Some(context.clone());
    }

    pub(crate) fn texture(
        &self,
        ctx: &egui::Context,
        path: &Path,
        background: egui::Color32,
        id: usize,
    ) -> LocalTextureStatus {
        self.inner.checked(LocalTextureStatus::Failed, || {
            self.request_texture(ctx, path, background, id)
        })
    }

    fn request_texture(
        &self,
        ctx: &egui::Context,
        path: &Path,
        background: egui::Color32,
        id: usize,
    ) -> LocalTextureStatus {
        self.set_repaint_context(ctx);
        let key = RequestKey {
            path: path.to_path_buf(),
            background,
        };
        let max_texture_side = ctx.input(|input| input.max_texture_side);
        if let Some(texture) = self.cached_texture(&key) {
            self.retry_watch(path);
            self.store_active_texture(key, texture.clone());
            return LocalTextureStatus::Ready(texture);
        }
        if let Some(texture) = self.active_texture(&key) {
            self.retry_watch(path);
            return LocalTextureStatus::Ready(texture.clone());
        }
        match self.request_with_limit(path, background, max_texture_side) {
            LocalImageStatus::Ready(image) => self.build_texture(ctx, key, image, id),
            LocalImageStatus::Pending => LocalTextureStatus::Pending,
            LocalImageStatus::Failed(error) => LocalTextureStatus::Failed(error),
        }
    }

    fn cached_texture(&self, key: &RequestKey) -> Option<super::LocalImageTexture> {
        let cache = self.inner.access(&self.inner.cache)?;
        cache.textures.get(key).cloned()
    }

    fn active_texture(&self, key: &RequestKey) -> Option<super::LocalImageTexture> {
        let mut cache = self.inner.access(&self.inner.cache)?;
        let (texture, seen) = cache.active_textures.get_mut(key)?;
        *seen = self.inner.active_frame.load(Ordering::Acquire);
        Some(texture.clone())
    }
}
