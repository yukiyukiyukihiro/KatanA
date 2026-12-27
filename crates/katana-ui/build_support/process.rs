/* WHY: ビルド時の依存循環を避け、実行時と同じコマンド生成規則を使う。 */
#[path = "../../katana-core/src/system/process.rs"]
mod process;
#[path = "../../katana-core/src/system/types.rs"]
mod types;

fn create_build_command(program: &str) -> std::process::Command {
    types::ProcessService::create_command(program)
}
