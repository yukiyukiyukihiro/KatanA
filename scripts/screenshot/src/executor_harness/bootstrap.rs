use super::frame_progress::step_opens_document;
use super::*;
#[path = "bootstrap_steps.rs"]
mod bootstrap_steps;
use bootstrap_steps::execute_steps;

pub(crate) struct ScreenshotRun<'a> {
    pub(crate) request: &'a crate::request::Request,
    pub(crate) fixture_env: &'a crate::fixture::FixtureEnv,
    pub(crate) output_dir: &'a Path,
    pub(crate) memory_diagnostics: bool,
}

impl ScreenshotRun<'_> {
    pub(crate) fn run(self) -> Result<()> {
        let (width, height) = viewport_size(&self.request.steps)?;
        validate_viewport(width, height)?;
        let fixture = &self.request.fixture;
        katana_ui::i18n::I18nOps::set_language(fixture.settings.locale.as_deref().unwrap_or("en"));
        let workspace = self.fixture_env.workspace_dir.clone();
        let http_server = start_http_server(fixture, workspace.as_deref())?;
        let settings = self.fixture_env.config_dir.join("settings.json");
        let harness = build_harness(width, height, settings, workspace.clone())?;
        self.run_steps(harness, workspace, http_server)
    }

    fn run_steps(
        self,
        mut harness: Harness<'static, KatanaApp>,
        workspace: Option<PathBuf>,
        http_server: Option<FixtureHttpServer>,
    ) -> Result<()> {
        let steps = &self.request.steps;
        for _ in 0..INITIAL_HARNESS_FRAMES {
            harness.step();
        }
        install_preview_controls(&harness, &self.request.fixture);
        let mut session = create_execution(
            harness,
            workspace,
            http_server,
            self.output_dir,
            self.memory_diagnostics,
            !steps.iter().any(step_opens_document),
        )?;
        execute_steps(&mut session, steps)?;
        ensure!(
            session.recording.is_none(),
            "record_start was called but record_stop was not reached"
        );
        Ok(())
    }
}

fn viewport_size(steps: &[Step]) -> Result<(f32, f32)> {
    let launch = steps.iter().find_map(|step| match step {
        Step::Launch(launch) => Some(launch),
        _ => None,
    });
    launch.map_or(
        Ok((DEFAULT_VIEWPORT_WIDTH, DEFAULT_VIEWPORT_HEIGHT)),
        |step| step.viewport_size(),
    )
}

fn validate_viewport(width: f32, height: f32) -> Result<()> {
    ensure!(
        width.is_finite() && height.is_finite() && width > 0.0 && height > 0.0,
        "logical viewport dimensions must be positive and finite"
    );
    Ok(())
}

fn start_http_server(
    fixture: &Fixture,
    workspace_dir: Option<&Path>,
) -> Result<Option<FixtureHttpServer>> {
    fixture
        .http_server
        .as_ref()
        .map(|config| {
            let root = workspace_dir.context("HTTP fixture requires a workspace directory")?;
            FixtureHttpServer::start(root, config)
        })
        .transpose()
}

fn build_harness(
    width: f32,
    height: f32,
    settings_path: PathBuf,
    workspace: Option<PathBuf>,
) -> Result<Harness<'static, KatanaApp>> {
    let state = create_app_state(create_settings(settings_path))?;
    Ok(Harness::builder()
        .with_size(egui::vec2(width, height))
        .with_pixels_per_point(HARNESS_PIXELS_PER_POINT)
        .build_eframe(move |cc| build_app(&cc.egui_ctx, state, workspace)))
}

fn build_app(ctx: &egui::Context, state: AppState, workspace: Option<PathBuf>) -> KatanaApp {
    let preset = katana_core::markdown::color_preset::DiagramColorPreset::current();
    katana_ui::font_loader::SystemFontLoader::setup_fonts(ctx, preset, None, None);
    katana_ui::svg_loader::KatanaSvgLoader::install(ctx);
    install_icons(ctx, &state.config.settings);
    let mut app = KatanaApp::new(state);
    app.skip_splash();
    app.disable_update_check_for_test();
    app.disable_changelog_popup_for_test();
    if let Some(workspace) = workspace {
        app.trigger_action(AppAction::OpenWorkspace(workspace));
    }
    app
}

fn create_settings(path: PathBuf) -> katana_platform::SettingsService {
    use katana_platform::SettingsService;
    let repo = katana_platform::JsonFileRepository::new(path);
    SettingsService::new(Box::new(repo))
}

fn install_icons(ctx: &egui::Context, settings: &katana_platform::SettingsService) {
    let icon_pack = settings.settings().theme.icon_pack.clone();
    let icon_settings = settings.settings().icon.clone();
    katana_ui::IconRegistry::install_pack_by_id(ctx, &icon_pack, &icon_settings);
}

fn create_app_state(settings: katana_platform::SettingsService) -> Result<AppState> {
    use katana_core::{ai::AiProviderRegistry, plugin::PluginRegistry};
    let mut state = AppState::new(
        AiProviderRegistry::new(),
        PluginRegistry::new(),
        settings,
        std::sync::Arc::new(katana_platform::InMemoryCacheService::default()),
    );
    let config = state.config.settings.settings_mut();
    config.terms_accepted_version = Some(katana_ui::about_info::APP_VERSION.to_string());
    config.updates.previous_app_version = Some(katana_ui::about_info::APP_VERSION.to_string());
    state.global_workspace = katana_platform::workspace::GlobalWorkspaceService::new(Box::new(
        katana_platform::workspace::InMemoryWorkspaceRepository::default(),
    ));
    ensure!(
        state.config.try_save_settings(),
        "failed to save fixture settings: {:?}",
        state.config.settings_save_error
    );
    Ok(state)
}

fn install_preview_controls(harness: &Harness<'static, KatanaApp>, fixture: &Fixture) {
    if let Some(show_controls) = fixture.settings.preview_show_diagram_controls {
        harness.ctx.data_mut(|data| {
            data.insert_temp(
                egui::Id::unique("katana_preview_diagram_controls"),
                show_controls,
            );
        });
    }
}

fn create_execution(
    harness: Harness<'static, KatanaApp>,
    workspace: Option<PathBuf>,
    http_server: Option<FixtureHttpServer>,
    output_dir: &Path,
    memory_diagnostics: bool,
    auto_select_first_file: bool,
) -> Result<Execution<'static>> {
    let output_dir = output_dir.to_path_buf();
    Ok(Execution {
        harness,
        recording: None,
        output_dir: output_dir.clone(),
        workspace_dir_for_lookup: workspace,
        auto_select_first_file,
        http_server,
        memory_observer: MemoryObserver::new(memory_diagnostics, &output_dir)?,
        observed_frames: ObservedFrameProgress::default(),
        runtime_snapshots: HashMap::new(),
        step_index: 0,
    })
}
