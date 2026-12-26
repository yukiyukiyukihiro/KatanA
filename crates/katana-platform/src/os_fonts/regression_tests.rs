use super::OsFontScanner;
use katana_core::system::ProcessService;

#[test]
fn regression_scan_fonts_uses_userprofile_when_home_is_unset() {
    if std::env::var_os("KATANA_PLATFORM_FONT_CHILD").is_some() {
        assert_userprofile_font_discovered();
        return;
    }

    let root = tempfile::tempdir().unwrap();
    let font_dir = root.path().join(font_directory());
    std::fs::create_dir_all(&font_dir).unwrap();
    std::fs::write(font_dir.join("FallbackFont.ttf"), []).unwrap();
    let output = ProcessService::create_command(std::env::current_exe().unwrap().to_str().unwrap())
        .args([
            "--exact",
            "os_fonts::regression_tests::regression_scan_fonts_uses_userprofile_when_home_is_unset",
            "--nocapture",
        ])
        .env_remove("HOME")
        .env_remove("LOCALAPPDATA")
        .env("USERPROFILE", root.path())
        .env("KATANA_PLATFORM_FONT_CHILD", "1")
        .output()
        .unwrap();
    assert!(
        output.status.success() && String::from_utf8_lossy(&output.stdout).contains("1 passed"),
        "child test failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn assert_userprofile_font_discovered() {
    let userprofile = std::env::var_os("USERPROFILE").unwrap();
    let expected = std::path::PathBuf::from(userprofile)
        .join(font_directory())
        .join("FallbackFont.ttf");
    let fonts = OsFontScanner::scan_fonts();
    let (_, actual) = fonts
        .iter()
        .find(|(name, _)| name == "FallbackFont")
        .expect("USERPROFILE font");
    assert_eq!(std::path::Path::new(actual), expected);
}

#[test]
fn regression_scan_directory_ignores_non_directory_errors() {
    let root = tempfile::tempdir().unwrap();
    let not_a_directory = root.path().join("font-file");
    std::fs::write(&not_a_directory, []).unwrap();
    let mut fonts = Vec::new();

    OsFontScanner::scan_directory(&not_a_directory, &mut fonts);

    assert!(fonts.is_empty());
}

#[cfg(target_os = "linux")]
const fn font_directory() -> &'static str {
    ".local/share/fonts"
}

#[cfg(target_os = "macos")]
const fn font_directory() -> &'static str {
    "Library/Fonts"
}

#[cfg(target_os = "windows")]
const fn font_directory() -> &'static str {
    r"AppData\Local\Microsoft\Windows\Fonts"
}

#[test]
fn font_scan_continues_when_an_entry_disappears() {
    let root = tempfile::tempdir().expect("font root");
    let missing = root.path().join("missing.ttf");
    let valid = root.path().join("Readable.ttf");
    std::fs::write(&valid, []).expect("font file");
    let paths = [missing, valid.clone()].into_iter().map(|path| {
        let kind = std::fs::symlink_metadata(&path)?.file_type();
        Ok((path, kind))
    });
    let mut fonts = Vec::new();
    OsFontScanner::scan_paths(root.path(), paths, &mut fonts);
    assert_eq!(
        fonts,
        [("Readable".to_owned(), valid.display().to_string())]
    );
}
