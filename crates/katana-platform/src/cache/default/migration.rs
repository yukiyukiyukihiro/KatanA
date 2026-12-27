use crate::cache::{PersistentData, PersistentEntryEnvelope, PersistentKey};

use super::types::DefaultCacheService;

pub(super) fn write_entry_file(
    kv_dir: &std::path::Path,
    file_name: &str,
    json: String,
) -> std::io::Result<()> {
    let target_path = kv_dir.join(file_name);
    let temp_path = kv_dir.join(format!("{file_name}.tmp"));
    std::fs::write(&temp_path, json)?;
    std::fs::rename(temp_path, target_path)
}

pub(super) fn write_persistent_entry(
    kv_dir: &std::path::Path,
    raw_key: &str,
    key: PersistentKey,
    value: &str,
) -> anyhow::Result<()> {
    let env = PersistentEntryEnvelope {
        storage_version: 2,
        key: key.clone(),
        value: value.to_owned(),
    };
    let file_name = key
        .target_filename()
        .unwrap_or_else(|| format!("unknown_{:x}.json", raw_key.len()));
    let json = serde_json::to_string_pretty(&env)?;
    std::fs::create_dir_all(kv_dir)?;
    write_entry_file(kv_dir, &file_name, json)?;
    Ok(())
}

impl DefaultCacheService {
    pub(super) fn init_and_migrate(
        old_json_path: &std::path::Path,
        kv_dir: &std::path::Path,
    ) -> Vec<(String, String)> {
        let _ = std::fs::create_dir_all(kv_dir);
        Self::migrate_legacy_json(old_json_path, kv_dir);
        Self::load_kv_entries(kv_dir)
    }

    fn migrate_legacy_json(old_json_path: &std::path::Path, kv_dir: &std::path::Path) {
        match crate::stored_file::StoredFile::json::<PersistentData>(old_json_path) {
            Ok(Some(old_data)) => {
                Self::write_legacy_entries(old_json_path, kv_dir, old_data.entries)
            }
            Ok(None) => (),
            Err(error) if error.is::<serde_json::Error>() => {
                tracing::warn!(%error,"Removing malformed legacy cache");
                Self::remove_legacy(old_json_path);
            }
            Err(error) => tracing::error!(%error,"Cannot read legacy cache, preserving it"),
        }
    }

    fn remove_legacy(path: &std::path::Path) {
        if let Err(error) = std::fs::remove_file(path) {
            tracing::warn!(%error,?path,"Cannot remove legacy cache");
        }
    }

    fn write_legacy_entries(
        old_json_path: &std::path::Path,
        kv_dir: &std::path::Path,
        entries: Vec<(String, String)>,
    ) {
        let mut failure = false;
        for (k, v) in entries {
            let Some(key) = PersistentKey::from_raw_key(&k) else {
                continue;
            };
            let env = PersistentEntryEnvelope {
                storage_version: 1,
                key: key.clone(),
                value: v,
            };
            let Some(file_name) = key.target_filename() else {
                continue;
            };
            let written = serde_json::to_string_pretty(&env)
                .map_err(std::io::Error::other)
                .and_then(|json| write_entry_file(kv_dir, &file_name, json));
            if let Err(error) = written {
                tracing::error!(%error, "Cannot migrate cache entry");
                failure = true;
            }
        }
        if !failure {
            /* WHY: Only delete the legacy file after all IO succeeded to avoid data loss on partial migration. */
            Self::remove_legacy(old_json_path);
        }
    }

    fn load_kv_entries(kv_dir: &std::path::Path) -> Vec<(String, String)> {
        let mut map = Vec::new();
        let Ok(entries) = std::fs::read_dir(kv_dir) else {
            return map;
        };
        for entry in entries.flatten() {
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            if !file_type.is_file() {
                continue;
            }
            Self::try_load_kv_entry(&entry, kv_dir, &mut map);
        }
        map
    }

    fn try_load_kv_entry(
        entry: &std::fs::DirEntry,
        kv_dir: &std::path::Path,
        map: &mut Vec<(String, String)>,
    ) {
        let inner_path = entry.path();
        if inner_path.extension().and_then(|s| s.to_str()) != Some("json") {
            return;
        }
        let env = match crate::stored_file::StoredFile::json::<PersistentEntryEnvelope>(&inner_path)
        {
            Ok(Some(env)) => env,
            Ok(None) => return,
            Err(error) => {
                tracing::warn!(%error,path=?inner_path,"Cannot restore cache entry");
                return;
            }
        };
        if Self::is_stale_mermaid(&env) {
            let _ = std::fs::remove_file(&inner_path);
            return;
        }
        if !Self::ensure_canonical_path(entry, &env, kv_dir, &inner_path) {
            return;
        }
        if let Some(raw_key) = env.key.to_raw_key() {
            map.push((raw_key, env.value));
        }
    }

    fn is_stale_mermaid(env: &PersistentEntryEnvelope) -> bool {
        if let PersistentKey::Diagram {
            ref diagram_kind, ..
        } = env.key
        {
            /* WHY: Mermaid SVG format changed in v2; old entries are stale and must be evicted. */
            return diagram_kind == "mermaid" && env.storage_version < 2;
        }
        false
    }

    fn ensure_canonical_path(
        entry: &std::fs::DirEntry,
        env: &PersistentEntryEnvelope,
        kv_dir: &std::path::Path,
        inner_path: &std::path::Path,
    ) -> bool {
        let Some(target_filename) = env.key.target_filename() else {
            return true;
        };
        if entry.file_name() == std::ffi::OsStr::new(&target_filename) {
            return true;
        }
        let canonical_path = kv_dir.join(&target_filename);
        if canonical_path.exists() {
            let _ = std::fs::remove_file(inner_path);
            return false;
        }
        std::fs::rename(inner_path, &canonical_path).is_ok()
    }
}
