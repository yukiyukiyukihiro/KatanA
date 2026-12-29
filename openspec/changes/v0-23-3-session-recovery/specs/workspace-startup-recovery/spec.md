## ADDED Requirements

### Requirement: 重いセッションから保存状態を失わずに復旧する

The desktop MUST recover from failed session restoration without requiring manual deletion of workspace settings or silently losing saved tabs.

#### Scenario: 大量のタブを復元する

- **WHEN** Office と PDF を含む保存済みワークスペースで起動し、終了して再び起動する
- **THEN** 元のタブ構成が保持され、既存のメモリと応答時間の基準を満たす

#### Scenario: 前回の復元が中断した

- **WHEN** 実際の復元中にプロセスが終了し、次回起動する
- **THEN** 復元の失敗を繰り返さず操作でき、設定を残したまま保留した文書を再度開ける
