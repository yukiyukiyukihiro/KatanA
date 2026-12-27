use crate::Violation;
use std::path::Path;

mod contracts;
mod scans;

pub struct ForegroundSurfaceOps;

impl ForegroundSurfaceOps {
    pub fn lint(workspace_root: &Path) -> Vec<Violation> {
        let sources = match contracts::ForegroundSurfaceContractOps::load(workspace_root) {
            Ok(sources) => sources,
            Err(error) => return vec![error],
        };
        let mut violations = contracts::ForegroundSurfaceContractOps::lint(&sources);
        scans::ForegroundSurfaceScanOps::lint(workspace_root, &mut violations);

        violations
    }
}
