# release-verification Specification

## Purpose

公開元と配布物の対応、任意の配布先への登録を検証する。

## Requirements

### Requirement: 公開元と証跡の一致

The release SHALL admit only verifiable results for the intended source and execution conditions.

#### Scenario: リリース PR のマージ

- **WHEN** リポジトリ所有者が同じリポジトリの `release/vX.Y.Z` を `master` にマージする
- **THEN** マージコミット、版、CI の成功、3 OS の配布物を照合した上で、一度だけ自動公開する
- **AND** 手動実行やタグの push では公開せず、既存のタグや配布物を上書きしない

#### Scenario: 検証結果を再利用する場合

- **WHEN** 成功結果の入力、環境、出所、有効期限のいずれかを確認できない
- **THEN** 成功として扱わず検査を再実行するか公開を止める

### Requirement: 任意の WinGet 登録

The publisher SHALL avoid duplicate submissions and report sanitized target status.

#### Scenario: 既存の版または提出が見つかった場合

- **WHEN** 同一パッケージの対象版が既に登録済みまたは提出中である
- **THEN** 重複送信を避け、理由を記録する

#### Scenario: 参照や提出を拒否された場合

- **WHEN** 同期状況を取得できないか参照作成が拒否される
- **THEN** 機密情報を含めずに判明した理由を記録し、製品公開と個別に結果を示す

### Requirement: WinGet 申請前のフォーク同期

The publisher SHALL fast-forward only the verified submission fork when it is strictly behind its upstream, and verify both tips before submission.

#### Scenario: 申請用フォークが上流より遅れている

- **WHEN** 未申請の版で配布物とマニフェストが一致し、提出者、フォーク、上流、既定ブランチと遅れだけの履歴を確認できる
- **THEN** 確認した上流コミットまで非強制で更新し、更新応答と再取得した両方の先端が一致した場合だけ重複確認へ進む
- **AND** 送信直前に登録済みまたは申請中と判明した版を送信しない

#### Scenario: 更新が不要な場合

- **WHEN** 同じ版が登録済みか申請中、または重複の有無が不明である
- **THEN** フォークを更新せず、申請もしない

#### Scenario: 上流と同期済みの場合

- **WHEN** 検証した上流とフォークの先端が同一である
- **THEN** 更新を行わず送信直前の重複確認へ進む

#### Scenario: 安全な同期を確認できない場合

- **WHEN** 独自の先行や分岐があるか、提出先の照合、状態の判定、更新または更新後の検証に失敗する
- **THEN** WinGet 申請を中止し、認証情報を含めずに同期前の状態と結果を記録する
- **AND** 他の配布先と製品公開の結果を保持する
