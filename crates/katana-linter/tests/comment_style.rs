use katana_linter::rules::CommentStyleOps;

#[test]
fn reports_comment_rules_with_original_locations_and_messages() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("fixture.rs");
    std::fs::write(&path, "// plain\n/// WHY: reason\n//! module\n/* SAFETY: reason */\n/// text TODO: later\nlet s = \"//\";\n").unwrap();
    let syntax = syn::parse_file("").unwrap();
    let violations = CommentStyleOps::lint(&path, &syntax);
    assert_eq!(violations.len(), 2);
    assert_eq!((violations[0].line, violations[0].column), (1, 1));
    assert_eq!(
        violations[0].message,
        "Standard `//` comments are prohibited to save AI context. Use `/* WHY:`, `/// SAFETY:`, or `/// TODO:` for logic annotations."
    );
    assert_eq!((violations[1].line, violations[1].column), (5, 1));
    assert_eq!(
        violations[1].message,
        "Annotations containing WHY/SAFETY/TODO must strictly start with the keyword."
    );
}

#[test]
fn missing_file_reports_an_input_error() {
    let dir = tempfile::tempdir().unwrap();
    let syntax = syn::parse_file("").unwrap();
    let path = dir.path().join("missing.rs");
    let violations = CommentStyleOps::lint(&path, &syntax);
    assert_eq!(violations.len(), 1);
    assert_eq!(violations[0].file, path);
    assert!(violations[0].message.contains("read error"));
}
