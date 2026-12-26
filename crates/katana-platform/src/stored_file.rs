use serde::de::DeserializeOwned;
use std::{fs, io, path::Path};

pub(crate) struct StoredFile;

impl StoredFile {
    pub(crate) fn text(path: &Path) -> io::Result<Option<String>> {
        match fs::read_to_string(path) {
            Ok(text) => Ok(Some(text)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
    }

    pub(crate) fn json<T: DeserializeOwned>(path: &Path) -> anyhow::Result<Option<T>> {
        let Some(text) = Self::text(path)? else {
            return Ok(None);
        };
        Ok(Some(serde_json::from_str(&text)?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_missing_files_are_absent() -> anyhow::Result<()> {
        let directory = tempfile::tempdir()?;
        let path = directory.path().join("settings.json");
        assert!(StoredFile::json::<u32>(&path)?.is_none());
        fs::write(&path, "invalid")?;
        assert!(StoredFile::json::<u32>(&path).is_err());
        assert_eq!(fs::read_to_string(&path)?, "invalid");
        assert!(StoredFile::text(directory.path()).is_err());
        fs::write(&path, "7")?;
        assert_eq!(StoredFile::json::<u32>(&path)?, Some(7));
        Ok(())
    }
}
