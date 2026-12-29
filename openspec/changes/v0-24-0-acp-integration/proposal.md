## Why

v0.23.0 で接続した KCU のチャット表示に対し、v0.24.0 で AI への要求と応答を共通化する。プロバイダーの違いを文書編集やプレビューに持ち込まない。

## What Changes

- 公開版の `katana-acp-client` を採用し、要求、応答、エラー、文書の文脈を扱う型を共通化する。
- 既存の Ollama 接続は動作を維持し、チャットの機能追加と独自の接続実装の撤去は v0.25.0 に引き継ぐ。

## Capabilities

### New Capabilities

追加なし。

### Modified Capabilities

- `ai-provider-abstraction` — 正規化した AI 要求を ACP の公開契約へ接続する。

## Impact

KatanA の AI モジュールと依存定義。KUC・KCU の画面と AI 未設定時の振る舞いを維持する。
