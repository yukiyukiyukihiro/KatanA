use crate::Violation;
use std::fs;
use std::path::{Path, PathBuf};

pub struct LinterSourceOps;

impl LinterSourceOps {
    pub fn read(path: &Path) -> Result<String, Violation> {
        fs::read_to_string(path).map_err(|error| Violation {
            file: path.to_path_buf(),
            line: 0,
            column: 0,
            message: format!("Linter input read error: {error}"),
        })
    }

    pub fn read_dir(path: &Path) -> Result<fs::ReadDir, Violation> {
        fs::read_dir(path).map_err(|error| Violation {
            file: path.to_path_buf(),
            line: 0,
            column: 0,
            message: format!("Linter input directory read error: {error}"),
        })
    }

    pub fn missing(path: PathBuf, reason: impl Into<String>) -> Violation {
        Violation {
            file: path,
            line: 0,
            column: 0,
            message: format!("Linter input unavailable: {}", reason.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::LinterSourceOps;
    use std::path::Path;

    #[test]
    fn unreadable_input_is_an_error_with_path() {
        let error = LinterSourceOps::read(Path::new("missing-linter-input.rs")).unwrap_err();
        assert_eq!(error.file, Path::new("missing-linter-input.rs"));
        assert!(error.message.contains("Linter input read error"));
    }
}
