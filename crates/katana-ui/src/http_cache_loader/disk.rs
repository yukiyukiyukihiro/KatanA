use std::{
    fmt::Write as _,
    path::{Path, PathBuf},
};

use katana_platform::cache::PlatformCachePathResolver;
use sha2::{Digest, Sha256};

use super::types::{CacheMetadata, CachedFile};

pub(crate) const HTTP_IMAGE_CACHE_DIR: &str = "http-image-cache";
pub(crate) const CACHE_BODY_EXTENSION: &str = "bin";
pub(crate) const CACHE_META_EXTENSION: &str = "json";

pub(crate) struct HttpCacheDiskOps;

impl HttpCacheDiskOps {
    pub(crate) fn default_http_cache_dir() -> PathBuf {
        PlatformCachePathResolver::cache_root().join(HTTP_IMAGE_CACHE_DIR)
    }

    pub(crate) fn cache_key(uri: &str) -> String {
        let digest = Sha256::digest(uri.as_bytes());
        let mut key = String::with_capacity(digest.len() * 2);
        for byte in digest {
            let _ = write!(&mut key, "{byte:02x}");
        }
        key
    }

    pub(crate) fn write_cached_file_for_uri(
        cache_dir: &Path,
        uri: &str,
        file: &CachedFile,
    ) -> anyhow::Result<()> {
        let key = Self::cache_key(uri);
        let body_path = cache_dir.join(format!("{key}.{CACHE_BODY_EXTENSION}"));
        let meta_path = cache_dir.join(format!("{key}.{CACHE_META_EXTENSION}"));
        Self::write_cached_file(&body_path, &meta_path, file)
    }

    pub(crate) fn write_cached_file(
        body_path: &Path,
        meta_path: &Path,
        file: &CachedFile,
    ) -> anyhow::Result<()> {
        if let Some(parent) = body_path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        std::fs::write(body_path, &file.bytes)?;
        let metadata = CacheMetadata {
            mime: file.mime.clone(),
        };
        let meta_json = serde_json::to_vec(&metadata)?;
        std::fs::write(meta_path, meta_json)?;
        Ok(())
    }

    pub(crate) fn read_cached_file(body_path: &Path, meta_path: &Path) -> Option<CachedFile> {
        match Self::read_entry(body_path, meta_path) {
            Ok(entry) => Some(entry),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
            Err(error) => {
                tracing::warn!(%error,?body_path,"Ignoring unreadable HTTP cache entry");
                None
            }
        }
    }

    fn read_entry(body_path: &Path, meta_path: &Path) -> std::io::Result<CachedFile> {
        let metadata: CacheMetadata =
            serde_json::from_slice(&std::fs::read(meta_path)?).map_err(std::io::Error::other)?;
        let bytes = std::fs::read(body_path)?;
        Ok(CachedFile {
            bytes: bytes.into(),
            mime: metadata.mime,
        })
    }

    pub(super) fn clear_directory(dir: &Path) {
        let entries = match std::fs::read_dir(dir) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return,
            Err(error) => {
                tracing::warn!(%error,"Cannot enumerate HTTP cache");
                return;
            }
        };
        Self::remove_entries(entries);
    }

    pub(super) fn remove_entries(
        entries: impl Iterator<Item = std::io::Result<std::fs::DirEntry>>,
    ) {
        for item in entries {
            let path = match item {
                Ok(entry) => entry.path(),
                Err(error) => {
                    tracing::warn!(%error,"Cannot inspect HTTP cache entry");
                    continue;
                }
            };
            if path.is_dir() {
                if let Err(err) = std::fs::remove_dir_all(&path) {
                    tracing::warn!("Failed to clear cache subdir {}: {err}", path.display());
                }
            } else if let Err(err) = std::fs::remove_file(&path) {
                tracing::warn!("Failed to delete cache file {}: {err}", path.display());
            }
        }
    }

    pub(crate) fn remove_cache_file(body_path: &Path, meta_path: &Path) {
        for path in [body_path, meta_path] {
            if let Err(err) = std::fs::remove_file(path)
                && err.kind() != std::io::ErrorKind::NotFound
            {
                tracing::warn!("Failed to remove cache file {}: {err}", path.display());
            }
        }
    }
}
