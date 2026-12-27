use crate::Violation;
use crate::utils::LinterSourceOps;
use std::path::{Path, PathBuf};

pub struct LocaleDiscoveryOps;

impl LocaleDiscoveryOps {
    pub fn collect_locale_json_files(locale_dir: &Path) -> Result<Vec<PathBuf>, Violation> {
        let mut files: Vec<PathBuf> = LinterSourceOps::read_dir(locale_dir)?
            .map(|entry| {
                entry.map(|entry| entry.path()).map_err(|error| {
                    LinterSourceOps::missing(locale_dir.to_path_buf(), error.to_string())
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        files.retain(|path| {
            path.extension().is_some_and(|ext| ext == "json")
                && path
                    .file_name()
                    .is_some_and(|name| name != "languages.json")
        });
        files.sort();
        Ok(files)
    }

    pub fn locale_code_from_path(path: &Path) -> Option<String> {
        path.file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
    }
}
