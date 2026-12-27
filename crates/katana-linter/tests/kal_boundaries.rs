use katana_ast_lint::{KatanaAstLint, Violation, config::KalConfig};
use std::fs;

fn after_external_test_module(body_lines: usize) -> Vec<Violation> {
    let source = format!(
        "#[cfg(test)]\nmod external;\n{}fn span_probe(\n) {{\n{}}}\n",
        "const _: () = ();\n".repeat(166),
        "\n".repeat(body_lines),
    );
    check_source(&source)
}

fn check_source(source: &str) -> Vec<Violation> {
    let project = tempfile::tempdir().expect("create KAL fixture");
    let src = project.path().join("src");
    fs::create_dir(&src).expect("create fixture sources");
    let file = src.join("lib.rs");
    fs::write(&file, source).expect("write boundary fixture");
    let mut config: KalConfig =
        serde_json::from_str(include_str!("../../../kal.json")).expect("workspace KAL policy");
    let root = katana_linter::utils::LinterFileOps::workspace_root().expect("workspace root");
    for input in config.rules.values_mut().flat_map(|rule| &mut rule.inputs) {
        *input = root.join(&*input);
    }
    config.source_roots = vec![src];
    KatanaAstLint::with_config(config)
        .violations()
        .into_iter()
        .filter(|violation| violation.file == file)
        .collect()
}

#[test]
fn ast_linter_shared_kal_counts_production_after_external_tests() {
    let at_limit = after_external_test_module(29);
    assert!(at_limit.is_empty(), "{at_limit:?}");
    let over = after_external_test_module(30);
    assert_eq!(over.len(), 2, "{over:?}");
    assert!(over.iter().any(|v| v.message.contains("current: 201")));
    let function = over
        .iter()
        .find(|v| v.message.contains("span_probe"))
        .expect("function length violation");
    assert!(function.message.contains("current: 31"));
    assert_eq!((function.line, function.column), (169, 4));
}

#[test]
fn ast_linter_shared_kal_enforces_test_module_limits() {
    let fixture = |lines: usize| {
        format!(
            "#[cfg(test)]\nmod tests {{\n{}}}\n",
            "const _: () = ();\n".repeat(lines)
        )
    };
    assert!(check_source(&fixture(197)).is_empty());
    let over = check_source(&fixture(198));
    assert!(
        over.iter().any(|v| v.message.contains("current: 201")),
        "{over:?}"
    );
}

#[test]
fn ast_linter_shared_kal_rejects_deep_and_silent_test_code() {
    let source = r#"#[cfg(test)]
mod tests {
    fn probe(a:bool,b:bool,c:bool,d:bool) {
        if a { if b { if c { if d { return; } } } }
        let _value=std::fs::read_to_string("required").unwrap_or_default();
    }
}"#;
    let violations = check_source(source);
    for expected in ["Nesting depth 4", "loses its error"] {
        assert!(
            violations.iter().any(|v| v.message.contains(expected)),
            "{violations:?}"
        );
    }
}

#[test]
fn ast_linter_shared_kal_covers_product_build_and_verification_sources() {
    let config: KalConfig =
        serde_json::from_str(include_str!("../../../kal.json")).expect("workspace policy");
    for root in ["crates", "scripts"] {
        assert!(
            config
                .source_roots
                .iter()
                .any(|path| path == std::path::Path::new(root)),
            "missing {root}"
        );
    }
}
