use std::fs;
use std::path::Path;
use std::sync::OnceLock;

/* WHY: Service for discovering installed macOS fonts. */

mod font_directories;
mod types;
pub use types::OsFontScanner;
static SYSTEM_FONTS: OnceLock<Vec<(String, String)>> = OnceLock::new();

impl OsFontScanner {
    /* WHY: Returns a cached list of system fonts to avoid filesystem IO on every frame. */
    pub fn cached_fonts() -> &'static [(String, String)] {
        SYSTEM_FONTS.get_or_init(Self::scan_fonts).as_slice()
    }

    /* WHY: Scans standard macOS font directories for TTF, TTC, and OTF files.

    Returns a list of `(font_name, file_path)`. */
    pub fn scan_fonts() -> Vec<(String, String)> {
        let mut fonts = Vec::new();
        let home_dir = std::env::var("HOME")
            .or_else(|_| std::env::var("USERPROFILE"))
            .unwrap_or_default();
        let all_dirs = font_directories::search(&home_dir);

        for dir in all_dirs {
            Self::scan_directory(Path::new(&dir), &mut fonts);
        }

        Self::sort_fonts(&mut fonts, cfg!(target_os = "windows"));
        fonts.dedup_by(|a, b| a.0 == b.0);
        fonts
    }

    fn sort_fonts(fonts: &mut [(String, String)], case_insensitive: bool) {
        fonts.sort_by_cached_key(|(name, _)| {
            let key = if case_insensitive {
                name.to_ascii_lowercase()
            } else {
                name.clone()
            };
            (key, name.clone())
        });
    }

    /* WHY: Recursively unnested scan to adhere to maximum nest rules (2 levels focus). */
    pub fn scan_directory(dir: &Path, fonts: &mut Vec<(String, String)>) {
        let entries = match fs::read_dir(dir) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return,
            Err(error) => {
                tracing::warn!(%error,?dir,"Cannot scan font directory");
                return;
            }
        };
        let paths = entries.map(|item| {
            let entry = item?;
            Ok((entry.path(), entry.file_type()?))
        });
        Self::scan_paths(dir, paths, fonts);
    }

    fn scan_paths(
        dir: &Path,
        paths: impl Iterator<Item = std::io::Result<(std::path::PathBuf, fs::FileType)>>,
        fonts: &mut Vec<(String, String)>,
    ) {
        for item in paths {
            match item {
                Ok((path, kind)) => Self::scan_entry(&path, kind, fonts),
                Err(error) => tracing::warn!(%error, ?dir, "Cannot inspect font entry"),
            }
        }
    }

    fn scan_entry(path: &Path, file_type: fs::FileType, fonts: &mut Vec<(String, String)>) {
        if file_type.is_dir() {
            Self::scan_directory(path, fonts);
        } else if file_type.is_file() {
            Self::append_font_path(path, fonts);
        } else if file_type.is_symlink() {
            Self::process_entry(path, fonts);
        }
    }

    /* WHY: Extracted per-entry logic to ensure max 30 lines and 2 block nest rule. */
    pub fn process_entry(path: &Path, fonts: &mut Vec<(String, String)>) {
        if !path.is_file() {
            return;
        }
        Self::append_font_path(path, fonts);
    }

    fn append_font_path(path: &Path, fonts: &mut Vec<(String, String)>) {
        let ext = path
            .extension()
            .unwrap_or_default()
            .to_string_lossy()
            .to_lowercase();
        if ext != "ttf" && ext != "ttc" && ext != "otf" {
            /* WHY: Skip files with unsupported extensions. */
            return;
        }

        let name = path
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        let path_str = path.to_string_lossy().to_string();
        fonts.push((name, path_str));
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod regression_tests;
