#[test]
fn ast_linter_no_japanese_in_crates() {
    let rx = scan_crate_inputs();
    let mut violations = Vec::new();
    for failure in rx {
        violations.push(katana_linter::Violation {
            file: std::path::PathBuf::from(""),
            line: 0,
            column: 0,
            message: failure,
        });
    }

    if !violations.is_empty() {
        ViolationReporterOps::panic(
            "no-japanese-in-workspace",
            "Fix: Japanese text is permitted in Rust comments and documentation, but not in identifiers or code literals. Use Unicode escapes for test data. Other files retain the existing ja.json/resources exceptions.",
            &violations,
        );
    }
}

fn scan_crate_inputs() -> std::sync::mpsc::Receiver<String> {
    use ignore::WalkBuilder;
    let root = LinterFileOps::workspace_root()
        .expect("Test requirement")
        .join("crates");

    let (tx, rx) = std::sync::mpsc::channel();

    let walker = WalkBuilder::new(root).build_parallel();

    walker.run(|| {
        let tx = tx.clone();
        Box::new(move |result| {
            match result {
                Ok(entry) => inspect_entry(entry.path(), &tx),
                Err(error) => {
                    tx.send(format!(
                        "<walker>:0: Unable to enumerate lint input: {error}"
                    ))
                    .expect("lint receiver");
                }
            }
            ignore::WalkState::Continue
        })
    });

    drop(tx);

    rx
}

fn inspect_entry(path: &std::path::Path, tx: &std::sync::mpsc::Sender<String>) {
    if !path.is_file()
        || path.file_name().is_some_and(|name| name == "ja.json")
        || path.components().any(|c| c.as_os_str() == "resources")
    {
        return;
    }
    let content = match read_source_text(path) {
        Ok(Some(content)) => content,
        Ok(None) => return,
        Err(error) => {
            tx.send(format!(
                "{}:0: Unable to read lint input: {error}",
                path.display()
            ))
            .expect("lint receiver");
            return;
        }
    };
    if path.extension().is_some_and(|extension| extension == "rs") {
        for violation in japanese_source::scan(path, &content) {
            tx.send(violation).expect("lint receiver");
        }
        return;
    }
    inspect_non_rust(path, &content, tx);
}

fn read_source_text(path: &std::path::Path) -> std::io::Result<Option<String>> {
    let data = std::fs::read(path)?;
    /* WHY: MSIの画像は文字列ではない。拡張子と形式を併せて判定し、壊れたテキストは失敗させる。 */
    match path.extension().and_then(|ext| ext.to_str()) {
        Some("bmp") if data.starts_with(b"BM") => return Ok(None),
        Some("ico") if data.starts_with(&[0, 0, 1, 0]) => return Ok(None),
        _ => (),
    }
    String::from_utf8(data)
        .map(Some)
        .map_err(std::io::Error::other)
}

#[test]
fn ast_linter_rejects_bad_text_and_missing_inputs() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("code.rs");
    assert!(read_source_text(&path).is_err());
    std::fs::write(&path, [0xff]).unwrap();
    assert!(read_source_text(&path).is_err());
}

#[test]
fn image_input_requires_matching_extension_and_header() {
    let dir = tempfile::tempdir().expect("test directory");
    for (name, data) in [
        ("bitmap.bmp", b"BM\xff".as_slice()),
        ("icon.ico", b"\x00\x00\x01\x00\xff"),
    ] {
        let image = dir.path().join(name);
        std::fs::write(&image, data).expect("write image");
        assert_eq!(read_source_text(&image).expect("detected image"), None);
        let code = image.with_extension("rs");
        std::fs::write(&code, data).expect("write broken code");
        assert!(read_source_text(&code).is_err());
        std::fs::write(&image, [0xff]).expect("write broken header");
        assert!(read_source_text(&image).is_err());
    }
}

fn inspect_non_rust(path: &std::path::Path, content: &str, tx: &std::sync::mpsc::Sender<String>) {
    for (line_idx, line) in content.lines().enumerate() {
        if line.chars().any(japanese_source::is_japanese) {
            tx.send(format!(
                "{}:{}: Please remove Japanese text or use Unicode escapes for test strings.",
                path.display(),
                line_idx + 1
            ))
            .expect("lint receiver");
            break;
        }
    }
}

#[test]
fn ast_linter_no_hardcoded_os_commands() {
    let root = LinterFileOps::workspace_root().expect("Test requirement");
    let all_violations = katana_linter::rules::domains::os_command::OsCommandOps::lint(root);
    ViolationReporterOps::panic(
        "no-hardcoded-os-commands",
        "Fix: Do not hardcode OS shortcuts like `\\u{2318}` or use invalid placeholder keys. Use {{os_cmd:key}} in Markdown and resolve dynamically.",
        &all_violations,
    );
}
