fn build_settings_json(settings: &FixtureSettings, workspace_dir: Option<&Path>) -> String {
    let version = katana_ui::about_info::APP_VERSION;
    let mut value = serde_json::json!({
        "version":version,
        "terms_accepted_version":"1.0",
        "language":settings.locale.as_deref().unwrap_or("en"),
        "theme":fixture_theme(settings),
        "layout":{"explorer_default_visible":settings.explorer_visible.unwrap_or(false)},
        "behavior":{
            "auto_refresh": settings.auto_refresh.unwrap_or(true),
            "auto_refresh_interval_secs": settings.auto_refresh_interval_secs.unwrap_or(2.0),
            "slideshow_show_diagram_controls":settings.slideshow_show_diagram_controls.unwrap_or(true)
        },
        "updates":{"interval":"Never","previous_app_version":version}
    });
    if let Some(enabled) = settings.linter_enabled {
        value["linter"] = serde_json::json!({"enabled":enabled});
    }
    if let Some(workspace) =
        fixture_workspace(workspace_dir, settings.no_extension.unwrap_or(false))
    {
        value["workspace"] = workspace;
    }
    serde_json::to_string_pretty(&value).expect("serializable fixture settings")
}

fn fixture_theme(settings: &FixtureSettings) -> serde_json::Value {
    let theme = settings.theme.as_deref().unwrap_or("dark");
    let default_preset = if theme == "light" {
        "KatanaLight"
    } else {
        "KatanaDark"
    };
    let preset = settings.preset.as_deref().unwrap_or(default_preset);
    serde_json::json!({"theme":theme, "preset":preset})
}

fn fixture_workspace(directory: Option<&Path>, no_extension: bool) -> Option<serde_json::Value> {
    let mut workspace = serde_json::Map::new();
    if let Some(dir) = directory {
        workspace.insert(
            "last_workspace".to_owned(),
            serde_json::json!(dir.to_string_lossy()),
        );
    }
    if no_extension {
        workspace.insert(
            "visible_extensions".to_owned(),
            serde_json::json!(["md", "markdown", "txt", ""]),
        );
    }
    (!workspace.is_empty()).then_some(serde_json::Value::Object(workspace))
}
