## Why

v0.25.0 では、KUC 上の KCU と v0.24.0 の ACP 接続を使い、開いている文書について質問し、診断から修正候補を確認できるようにする。

## What Changes

- サイドパネルの表示・固定、モデル選択、送受信、ストリーミング、利用不能時の表示を接続する。
- KML の診断からファイル単位の差分を提示し、承認した変更だけを適用する。
- プロバイダーとチャット処理の重複を除去し、KatanA は文書・診断の情報と適用先を管理する。

## Capabilities

### New Capabilities

- `local-llm-chat` — 現在の文書に関するチャット。
- `local-llm-lint-autofix` — 診断に基づく修正の確認と適用。

### Modified Capabilities

- `ai-provider-abstraction` — プロバイダーの実装とアプリ側の状態管理を分ける。

## Impact

AI モジュール、KCU のサイドパネル、設定、診断、KLE の編集履歴と保存処理。
