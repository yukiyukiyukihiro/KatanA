## Why

KUC に移行したデスクトップ版を v1.0.0 として公開する前に、文書の閲覧・編集・AI 提案の確認を通して表示と操作を検証する。

## What Changes

- 全機能の結合テスト実行・品質ゲート通過確認
- KUC 上でのレイアウト、アニメーション、アクセシビリティの調整
- `cargo clippy --workspace -- -D warnings` と `cargo fmt --all --check` のパス確認
- macOS / Linux / Windows 各プラットフォームでのビルド・動作確認
- リリースビルドの作成・公証・配布準備

## Capabilities

### Modified Capabilities

- 全 capability の統合検証・polish

## Impact

- KUC 移行、文書関連の後続パッチ、AI 機能拡張の完了状況を確認する。
- 全クレートの結合テスト
- macOS / Linux / Windows リリースビルド
