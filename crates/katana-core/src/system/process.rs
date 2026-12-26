use super::types::ProcessService;
use std::process::Command;

impl ProcessService {
    pub fn create_command(program: &str) -> Command {
        let command = Command::new(program);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            /* WHY: GUIのバックグラウンド処理やビルドでコンソール窓を表示させない。 */
            const CREATE_NO_WINDOW: u32 = 0x08000000;
            let mut command = command;
            command.creation_flags(CREATE_NO_WINDOW);
            command
        }
        #[cfg(not(windows))]
        command
    }
}
