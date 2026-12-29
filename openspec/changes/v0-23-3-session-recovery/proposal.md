## Why

大量の Office・PDF を含む環境で macOS が再起動を促し、保存状態の手動削除と復元対象の変更で回復した報告がある。原因を切り分け、保存データを保持したまま起動できるようにする。

## What Changes

- 大量文書の復元を新規プロセスで計測し、復元に伴う処理の同時数を制御する。
- 復元に失敗した対象だけを分離し、起動後に再試行できるようにする。

## Capabilities

### New Capabilities

- `workspace-startup-recovery` — 重いセッションから保存状態を失わずに復旧する。

### Modified Capabilities

既存の受入基準は維持する。

## Impact

ワークスペース復元、起動経路、KUC の復旧操作。[従来の報告](../post-v0-22-41-document-fidelity-regressions/evidence/next-release-startup-recovery-2026-10-14.md) を引き継ぐ。
