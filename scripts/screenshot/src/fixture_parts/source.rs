use std::io;
use std::path::{Path, PathBuf};

const GENERATED_ROOT: &str = "target/screenshot-fixtures";

#[derive(Default)]
pub(crate) struct FixtureSources {
    generated_dir: Option<PathBuf>,
}

impl FixtureSources {
    pub(crate) fn new(generated_dir: Option<PathBuf>) -> Self {
        Self { generated_dir }
    }

    pub(crate) fn resolve(&self, source: &str) -> io::Result<PathBuf> {
        let path = Path::new(source);
        /* WHY: リクエスト中の生成物だけを今回の生成先に結び、過去の出力を誤って使わない。 */
        let (Some(dir), Ok(relative)) = (
            self.generated_dir.as_deref(),
            path.strip_prefix(GENERATED_ROOT),
        ) else {
            return Ok(path.to_owned());
        };
        if dir.as_os_str().is_empty()
            || relative.as_os_str().is_empty()
            || !relative
                .components()
                .all(|part| matches!(part, std::path::Component::Normal(_)))
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("invalid generated fixture location for {source}"),
            ));
        }
        Ok(dir.join(relative))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const REQUEST: &str = "target/screenshot-fixtures/representative-with-external-hyperlink.pptx";

    #[test]
    fn generated_copy_is_bound_to_the_selected_directory() -> io::Result<()> {
        let dir = Path::new("isolated build/screenshot-fixtures");
        let selected = FixtureSources::new(Some(dir.to_owned())).resolve(REQUEST)?;
        assert_eq!(
            selected,
            dir.join("representative-with-external-hyperlink.pptx")
        );
        Ok(())
    }

    #[test]
    fn direct_invocation_and_checked_in_files_keep_their_source() -> io::Result<()> {
        assert_eq!(
            FixtureSources::default().resolve(REQUEST)?,
            Path::new(REQUEST)
        );
        for path in [
            "scripts/screenshot/fixtures/representative.pptx",
            "target/screenshot-fixtures-backup/representative.pptx",
        ] {
            assert_eq!(
                FixtureSources::new(Some(PathBuf::from("elsewhere"))).resolve(path)?,
                Path::new(path)
            );
        }
        Ok(())
    }

    #[test]
    fn generated_copy_rejects_empty_or_escaping_paths() {
        for name in ["", "../outside", "sub/../../outside"] {
            let path = format!("target/screenshot-fixtures/{name}");
            assert!(
                FixtureSources::new(Some(PathBuf::from("isolated")))
                    .resolve(&path)
                    .is_err()
            );
        }
        assert!(
            FixtureSources::new(Some(PathBuf::new()))
                .resolve(REQUEST)
                .is_err()
        );
    }
}
