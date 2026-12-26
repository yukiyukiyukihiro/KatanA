use super::OsFontScanner;

#[test]
fn windows_font_order_reaches_lowercase_arial_before_large_uppercase_fonts() {
    let mut fonts = vec![
        ("YuGothB".to_owned(), "large-collection".to_owned()),
        ("arialbd".to_owned(), "bold".to_owned()),
        ("Candara".to_owned(), "unrelated".to_owned()),
        ("arial".to_owned(), "regular".to_owned()),
    ];
    OsFontScanner::sort_fonts(&mut fonts, true);
    let names: Vec<_> = fonts.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["arial", "arialbd", "Candara", "YuGothB"]);
}

#[test]
fn non_windows_font_order_and_duplicate_priority_are_preserved() {
    let mut fonts = vec![
        ("arial".to_owned(), "first-directory".to_owned()),
        ("Arial".to_owned(), "uppercase".to_owned()),
        ("arial".to_owned(), "second-directory".to_owned()),
    ];
    for case_insensitive in [false, true] {
        OsFontScanner::sort_fonts(&mut fonts, case_insensitive);
        let paths: Vec<_> = fonts.iter().map(|(_, path)| path.as_str()).collect();
        assert_eq!(paths, ["uppercase", "first-directory", "second-directory"]);
    }
    fonts.dedup_by(|a, b| a.0 == b.0);
    let paths: Vec<_> = fonts.iter().map(|(_, path)| path.as_str()).collect();
    assert_eq!(paths, ["uppercase", "first-directory"]);
}

#[test]
fn discovers_fonts_in_nested_directories() {
    let root = tempfile::tempdir().unwrap();
    let nested = root.path().join("truetype").join("family");
    std::fs::create_dir_all(&nested).unwrap();
    let font = nested.join("InstalledFont.ttf");
    std::fs::write(&font, []).unwrap();
    std::fs::write(nested.join("readme.txt"), []).unwrap();
    let mut fonts = Vec::new();
    OsFontScanner::scan_directory(root.path(), &mut fonts);
    assert_eq!(
        fonts,
        vec![(
            "InstalledFont".to_owned(),
            font.to_string_lossy().into_owned()
        )]
    );
}

#[test]
#[cfg(unix)]
fn directory_symlinks_do_not_create_recursive_scan_cycles() {
    let root = tempfile::tempdir().unwrap();
    std::os::unix::fs::symlink(root.path(), root.path().join("cycle")).unwrap();
    let mut fonts = Vec::new();
    OsFontScanner::scan_directory(root.path(), &mut fonts);
    assert!(fonts.is_empty());
}

#[test]
#[cfg(unix)]
fn file_symlinks_keep_their_candidate_path() {
    let root = tempfile::tempdir().unwrap();
    let source = tempfile::tempdir().unwrap();
    let font = source.path().join("Source.otf");
    std::fs::write(&font, []).unwrap();
    let alias = root.path().join("Linked.ttf");
    std::os::unix::fs::symlink(&font, &alias).unwrap();
    let mut fonts = Vec::new();
    OsFontScanner::scan_directory(root.path(), &mut fonts);
    assert_eq!(
        fonts,
        vec![("Linked".to_owned(), alias.to_string_lossy().into_owned())]
    );
}

#[test]
#[cfg(unix)]
fn broken_file_symlinks_are_not_font_candidates() {
    let root = tempfile::tempdir().unwrap();
    std::os::unix::fs::symlink(
        root.path().join("Missing.otf"),
        root.path().join("Broken.ttf"),
    )
    .unwrap();
    let mut fonts = Vec::new();
    OsFontScanner::scan_directory(root.path(), &mut fonts);
    assert!(fonts.is_empty());
}
