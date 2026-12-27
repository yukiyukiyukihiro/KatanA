use super::content::{DiagramActiveToken, DiagramCacheIdentity};
use super::metrics::DiagramCacheMetrics;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

pub(super) struct DiagramSvgCacheStore;

impl DiagramSvgCacheStore {
    pub(super) fn write_svg(
        root: &Path,
        identity: &DiagramCacheIdentity,
        svg: &str,
    ) -> std::io::Result<()> {
        if !is_svg_payload(svg) {
            return Ok(());
        }
        let target_path = identity.cache_path(root);
        let Some(parent) = target_path.parent() else {
            return Ok(());
        };
        std::fs::create_dir_all(parent)?;
        let temp_path = temp_file_path(&target_path);
        std::fs::write(&temp_path, svg)?;
        std::fs::rename(temp_path, target_path)?;
        Ok(())
    }

    pub(super) fn prune_document(
        root: &Path,
        document_dir_name: &str,
        identities: &[DiagramCacheIdentity],
    ) -> std::io::Result<()> {
        let document_dir = root.join(document_dir_name);
        let active = identities
            .iter()
            .map(DiagramCacheIdentity::active_token)
            .collect::<HashSet<_>>();
        prune_document_dir(&document_dir, &active)
    }
}

fn prune_document_dir(
    document_dir: &Path,
    active: &HashSet<DiagramActiveToken>,
) -> std::io::Result<()> {
    let Some(kind_dirs) = cache_entries(document_dir)? else {
        return Ok(());
    };
    for item in kind_dirs {
        let kind_dir = item?;
        if !kind_dir.file_type()?.is_dir() {
            continue;
        }
        prune_kind_dir(&kind_dir.path(), active)?;
        remove_dir_if_empty(&kind_dir.path())?;
    }
    remove_dir_if_empty(document_dir)
}

fn cache_entries(dir: &Path) -> std::io::Result<Option<std::fs::ReadDir>> {
    match std::fs::read_dir(dir) {
        Ok(entries) => Ok(Some(entries)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

fn prune_kind_dir(kind_dir: &Path, active: &HashSet<DiagramActiveToken>) -> std::io::Result<()> {
    let name = kind_dir_name(kind_dir);
    let Some(entries) = cache_entries(kind_dir)? else {
        return Ok(());
    };
    for entry in entries {
        prune_cache_file(entry?.path(), &name, active)?;
    }
    Ok(())
}

fn prune_cache_file(
    path: PathBuf,
    kind_dir_name: &str,
    active: &HashSet<DiagramActiveToken>,
) -> std::io::Result<()> {
    if path.is_dir() {
        return Ok(());
    }
    let Some(checksum) = checksum_from_svg_file(&path) else {
        return std::fs::remove_file(path);
    };
    let token = DiagramActiveToken {
        kind_dir_name: kind_dir_name.to_string(),
        content_checksum: checksum.clone(),
    };
    if !active.contains(&token) {
        std::fs::remove_file(path)?;
        DiagramCacheMetrics::emit_pruned(kind_dir_name, &checksum);
    }
    Ok(())
}

fn kind_dir_name(kind_dir: &Path) -> String {
    kind_dir
        .file_name()
        .and_then(|it| it.to_str())
        .unwrap_or_default()
        .to_string()
}

fn checksum_from_svg_file(path: &Path) -> Option<String> {
    if path.extension().and_then(|it| it.to_str()) != Some("svg") {
        return None;
    }
    let stem = path.file_stem()?.to_str()?;
    stem.split('_').next().map(str::to_string)
}

fn remove_dir_if_empty(path: &Path) -> std::io::Result<()> {
    match std::fs::remove_dir(path) {
        Ok(()) => Ok(()),
        Err(error)
            if matches!(
                error.kind(),
                std::io::ErrorKind::NotFound | std::io::ErrorKind::DirectoryNotEmpty
            ) =>
        {
            Ok(())
        }
        Err(error) => Err(error),
    }
}

fn is_svg_payload(svg: &str) -> bool {
    svg.contains("<svg") && svg.contains("</svg>")
}

fn temp_file_path(target_path: &Path) -> PathBuf {
    let file_name = target_path
        .file_name()
        .and_then(|it| it.to_str())
        .unwrap_or("diagram.svg");
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |duration| duration.as_nanos());
    target_path.with_file_name(format!("{file_name}.tmp.{}-{nanos}", std::process::id()))
}
