use super::{HARNESS_PIXELS_PER_POINT, run_command_palette};
use egui_kittest::Harness;
use katana_ui::{app_state::AppState, shell::KatanaApp};
use std::path::PathBuf;
use tempfile::TempDir;

const TEST_VIEWPORT_WIDTH: f32 = 1280.0;
const TEST_VIEWPORT_HEIGHT: f32 = 800.0;

fn command_palette_harness(
    directory: &TempDir,
    document_path: PathBuf,
) -> Harness<'static, KatanaApp> {
    let settings_directory = directory.path().join("config");
    std::fs::create_dir_all(&settings_directory).expect("create isolated settings directory");
    let settings_path = settings_directory.join("settings.json");

    Harness::builder()
        .with_size(egui::vec2(TEST_VIEWPORT_WIDTH, TEST_VIEWPORT_HEIGHT))
        .with_pixels_per_point(HARNESS_PIXELS_PER_POINT)
        .build_eframe(move |cc| {
            let settings = install_palette_assets(&cc.egui_ctx, settings_path.clone());
            let state = palette_state(settings, document_path);
            let mut app = KatanaApp::new(state);
            app.skip_splash();
            app.disable_update_check_for_test();
            app.disable_changelog_popup_for_test();
            app
        })
}

fn install_palette_assets(
    ctx: &egui::Context,
    settings_path: PathBuf,
) -> katana_platform::SettingsService {
    let preset = katana_core::markdown::color_preset::DiagramColorPreset::current();
    katana_ui::font_loader::SystemFontLoader::setup_fonts(ctx, preset, None, None);
    katana_ui::svg_loader::KatanaSvgLoader::install(ctx);

    let repository = katana_platform::JsonFileRepository::new(settings_path);
    let settings = katana_platform::SettingsService::new(Box::new(repository));
    let icon_pack = settings.settings().theme.icon_pack.clone();
    let icon_settings = settings.settings().icon.clone();
    katana_ui::IconRegistry::install_pack_by_id(ctx, &icon_pack, &icon_settings);

    settings
}

fn palette_state(settings: katana_platform::SettingsService, document_path: PathBuf) -> AppState {
    use katana_core::{ai::AiProviderRegistry, plugin::PluginRegistry};
    let mut state = AppState::new(
        AiProviderRegistry::new(),
        PluginRegistry::new(),
        settings,
        std::sync::Arc::new(katana_platform::InMemoryCacheService::default()),
    );
    configure_palette_workspace(&mut state);
    state
        .document
        .open_documents
        .push(katana_core::document::Document::new(
            document_path,
            String::new(),
        ));
    state.document.active_doc_idx = Some(0);
    assert!(
        state.config.try_save_settings(),
        "persist isolated palette settings"
    );

    state
}

#[test]
fn command_palette_real_text_input_respects_active_document_operations() -> anyhow::Result<()> {
    let temporary = tempfile::tempdir().expect("create isolated palette settings");
    let document_path = temporary.path().join("policy.pdf");
    std::fs::write(&document_path, b"%PDF-1.7\n")?;
    let mut harness = command_palette_harness(&temporary, document_path);

    run_command_palette(&mut harness, None, ">", false, false, 0.0, 0.0)?;

    let palette = &harness.state_mut().app_state_mut().command_palette;
    assert!(
        palette.is_open,
        "the real palette UI remains open for inspection"
    );
    assert_eq!(palette.current_query, ">");
    let result_ids: Vec<&str> = palette
        .results
        .iter()
        .map(|result| result.id.as_str())
        .collect();
    assert_pdf_commands(&result_ids);
    Ok(())
}

fn assert_pdf_commands(result_ids: &[&str]) {
    assert!(result_ids.contains(&"view.command_palette"));
    for unavailable_id in [
        "view.toggle_split_mode",
        "view.toggle_code_preview",
        "view.toggle_slideshow",
    ] {
        assert!(
            !result_ids.contains(&unavailable_id),
            "PDF operation {unavailable_id} must not appear in the real command palette"
        );
    }
}

fn configure_palette_workspace(state: &mut AppState) {
    state.config.settings.settings_mut().terms_accepted_version =
        Some(katana_ui::about_info::APP_VERSION.to_string());
    state
        .config
        .settings
        .settings_mut()
        .updates
        .previous_app_version = Some(katana_ui::about_info::APP_VERSION.to_string());
    state.global_workspace = katana_platform::workspace::GlobalWorkspaceService::new(Box::new(
        katana_platform::workspace::InMemoryWorkspaceRepository::default(),
    ));
}
