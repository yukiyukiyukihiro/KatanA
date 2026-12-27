use crate::Violation;
use crate::utils::LinterSourceOps;

pub struct SettingsAlignmentOps;

impl SettingsAlignmentOps {
    pub fn check_settings_alignment(workspace_root: &std::path::Path) -> Vec<Violation> {
        let mut errors = Vec::new();
        let ui_root = workspace_root.join("crates/katana-ui/src");
        Self::check_no_checkbox_calls(&ui_root, &mut errors);
        Self::check_property_alignment(workspace_root, &mut errors);
        Self::check_layout_alignment(workspace_root, &mut errors);
        errors
    }

    fn check_property_alignment(workspace_root: &std::path::Path, errors: &mut Vec<Violation>) {
        let properties_path =
            workspace_root.join("crates/katana-ui/src/settings/tabs/linter/properties.rs");
        let content_props = match LinterSourceOps::read(&properties_path) {
            Ok(content) => content,
            Err(error) => {
                errors.push(error);
                return;
            }
        };

        Self::scan_property_lines(&content_props, &properties_path, errors);
    }

    fn scan_property_lines(content: &str, path: &std::path::Path, errors: &mut Vec<Violation>) {
        let mut in_string_array = false;
        for (i, line) in content.lines().enumerate() {
            if line.contains("fn render_string_array_property") {
                in_string_array = true;
            } else if line.contains("fn render_singleline_property") {
                in_string_array = false;
            }
            Self::check_property_line(line, i + 1, in_string_array, path, errors);
        }
    }

    fn check_property_line(
        line: &str,
        line_num: usize,
        in_string_array: bool,
        path: &std::path::Path,
        errors: &mut Vec<Violation>,
    ) {
        if in_string_array && line.contains("AlignCenter::new") {
            errors.push(Violation {
                file: path.to_path_buf(),
                line: line_num,
                column: 1,
                message: "Do not use `AlignCenter` for array properties, as it causes a layout breakdown (nested expanding constraints). Use `Accordion` instead.".to_string(),
            });
        }
        if line.contains("LabeledToggle") {
            errors.push(Violation {
                file: path.to_path_buf(),
                line: line_num,
                column: 1,
                message: "Do not use `LabeledToggle` in properties.rs. Use `AlignCenter::new().interactive(true)` with `ToggleOps::switch` to ensure perfect right-alignment and hover effects.".to_string(),
            });
        }
    }

    fn check_layout_alignment(workspace_root: &std::path::Path, errors: &mut Vec<Violation>) {
        let layout_path = workspace_root.join("crates/katana-ui/src/settings/tabs/layout.rs");
        let content_layout = match LinterSourceOps::read(&layout_path) {
            Ok(content) => content,
            Err(error) => {
                errors.push(error);
                return;
            }
        };

        for (i, line) in content_layout.lines().enumerate() {
            if line.contains("egui::Layout::top_down(egui::Align::Min)") {
                errors.push(Violation {
                    file: layout_path.clone(),
                    line: i + 1,
                    column: 1,
                    message: "Do not use `egui::Align::Min` for top_down layouts in settings, as it breaks right-alignment of list items. Use `egui::Align::Max`.".to_string(),
                });
            }
        }
    }

    fn check_no_checkbox_calls(dir: &std::path::Path, errors: &mut Vec<Violation>) {
        let entries = match LinterSourceOps::read_dir(dir) {
            Ok(entries) => entries,
            Err(error) => {
                errors.push(error);
                return;
            }
        };

        for entry in entries {
            let entry = match entry {
                Ok(entry) => entry,
                Err(error) => {
                    errors.push(LinterSourceOps::missing(
                        dir.to_path_buf(),
                        error.to_string(),
                    ));
                    continue;
                }
            };
            let path = entry.path();
            if path.is_dir() {
                Self::check_no_checkbox_calls(&path, errors);
            } else if path.extension().and_then(|it| it.to_str()) == Some("rs") {
                Self::check_no_checkbox_file(&path, errors);
            }
        }
    }

    fn check_no_checkbox_file(path: &std::path::Path, errors: &mut Vec<Violation>) {
        let content = match LinterSourceOps::read(path) {
            Ok(content) => content,
            Err(error) => {
                errors.push(error);
                return;
            }
        };

        for (i, line) in content.lines().enumerate() {
            if line.contains(".checkbox(") || line.contains("egui::Checkbox") {
                errors.push(Violation {
                    file: path.to_path_buf(),
                    line: i + 1,
                    column: 1,
                    message: "Do not use checkbox controls in KatanA UI. Use `LabeledToggle` or `ToggleOps::switch` instead.".to_string(),
                });
            }
        }
    }
}
