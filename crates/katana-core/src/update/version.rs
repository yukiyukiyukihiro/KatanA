use super::CheckUpdateError;
use super::release_client::{LATEST_RELEASE_API_URL, ReleaseClient};
use super::types::{ReleaseInfo, UpdateManager, UpdateOps};
use anyhow::Result;

impl UpdateOps {
    fn platform_asset_name() -> &'static str {
        #[cfg(target_os = "macos")]
        return "KatanA-macOS.zip";
        #[cfg(target_os = "windows")]
        return "KatanA-windows-x86_64.zip";
        #[cfg(target_os = "linux")]
        return "KatanA-linux-x86_64.tar.gz";
        #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
        return "KatanA-macOS.zip";
    }

    fn build_download_url(tag_name: &str) -> String {
        format!(
            "https://github.com/HiroyukiFuruno/KatanA/releases/download/{}/{}",
            tag_name,
            Self::platform_asset_name()
        )
    }

    pub fn check_for_updates(&self, manager: &UpdateManager) -> Result<Option<ReleaseInfo>> {
        let url = manager
            .api_url_override
            .as_deref()
            .unwrap_or(LATEST_RELEASE_API_URL);

        Ok(Self::check_for_updates_from_url(
            &manager.current_version,
            url,
        )?)
    }

    pub fn is_newer_version(current: &str, latest: &str) -> bool {
        /* WHY: 履歴用のラベル付き見出しは配布版の更新候補にしない。 */
        match (Self::version_parts(current), Self::version_parts(latest)) {
            (Ok(installed), Ok(candidate)) => installed < candidate,
            (Err(error), _) | (_, Err(error)) => {
                tracing::warn!(%error, "Cannot compare invalid release numbers");
                false
            }
        }
    }

    fn version_parts(version: &str) -> Result<Vec<u32>, std::num::ParseIntError> {
        version
            .strip_prefix('v')
            .unwrap_or(version)
            .split(['.', '-'])
            .map(str::parse)
            .collect()
    }

    fn history_key(version: &str) -> Result<(Vec<u32>, bool), std::num::ParseIntError> {
        /* WHY: 旧版の履歴は同じ数値の後にラベル付きの項目を置き、ラベル名では順位を付けない。 */
        let labeled = version.rsplit_once('-').filter(|(_, label)| {
            label.starts_with(|c: char| c.is_ascii_alphabetic())
                && label.chars().all(|c| c.is_ascii_alphanumeric())
        });
        let number = labeled.map_or(version, |(number, _)| number);
        Ok((Self::version_parts(number)?, labeled.is_some()))
    }

    pub fn compare_versions(a: &str, b: &str) -> i8 {
        match (Self::history_key(a), Self::history_key(b)) {
            (Ok(left), Ok(right)) => left.cmp(&right) as i8,
            (Err(error), _) | (_, Err(error)) => {
                tracing::warn!(%error, "Cannot compare invalid changelog versions");
                0
            }
        }
    }

    pub fn check_for_updates_simple(
        current_version: &str,
    ) -> Result<Option<ReleaseInfo>, CheckUpdateError> {
        Self::check_for_updates_from_url(current_version, LATEST_RELEASE_API_URL)
    }

    fn check_for_updates_from_url(
        current_version: &str,
        url: &str,
    ) -> Result<Option<ReleaseInfo>, CheckUpdateError> {
        let Some(release) = ReleaseClient::fetch_latest_release(url)? else {
            return Ok(None);
        };
        let tag_version = release.tag_name.trim_start_matches('v');
        let curr_version = current_version.trim_start_matches('v');

        if !Self::is_newer_version(curr_version, tag_version) {
            Ok(None)
        } else {
            let download_url = Self::build_download_url(&release.tag_name);
            Ok(Some(ReleaseInfo {
                tag_name: release.tag_name,
                html_url: release.html_url,
                body: release.body,
                download_url,
            }))
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    #[cfg(target_os = "linux")]
    fn test_linux_update_asset_is_tar_gz() {
        let tag = "v0.22.11";
        assert_eq!(
            super::UpdateOps::platform_asset_name(),
            "KatanA-linux-x86_64.tar.gz"
        );
        assert_eq!(
            super::UpdateOps::build_download_url(tag),
            "https://github.com/HiroyukiFuruno/KatanA/releases/download/v0.22.11/KatanA-linux-x86_64.tar.gz"
        );
        assert!(super::UpdateOps::build_download_url(tag).ends_with(".tar.gz"));
    }

    #[test]
    #[cfg(target_os = "macos")]
    fn test_macos_update_asset_is_zip() {
        let tag = "v0.22.11";
        assert_eq!(super::UpdateOps::platform_asset_name(), "KatanA-macOS.zip");
        assert_eq!(
            super::UpdateOps::build_download_url(tag),
            "https://github.com/HiroyukiFuruno/KatanA/releases/download/v0.22.11/KatanA-macOS.zip"
        );
        assert!(super::UpdateOps::build_download_url(tag).ends_with(".zip"));
    }

    #[test]
    #[cfg(target_os = "windows")]
    fn test_windows_update_asset_is_zip() {
        let tag = "v0.22.11";
        assert_eq!(
            super::UpdateOps::platform_asset_name(),
            "KatanA-windows-x86_64.zip"
        );
        assert_eq!(
            super::UpdateOps::build_download_url(tag),
            "https://github.com/HiroyukiFuruno/KatanA/releases/download/v0.22.11/KatanA-windows-x86_64.zip"
        );
        assert!(super::UpdateOps::build_download_url(tag).ends_with(".zip"));
    }
}
