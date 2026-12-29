## Why

KatanA の入力、文書表示、チャット、ウィンドウ操作が egui と eframe に依存している。v0.23.0 で KUC を共通の UI 基盤にし、同じ文書を閲覧、編集、相談する操作を一つの画面で維持する。

## What Changes

- KUC（`katana-ui-core`）でウィンドウ、入力、描画、テーマと共通部品を接続する。
- KDV（`katana-document-viewer`）の表示と出力、KLE（`katana-language-editor`）の編集、KCU（`katana-chat-ui`）のチャットを組み合わせる。
- 日本語の変換中表示、カラー絵文字、選択、ショートカット、タブ復元、分割表示の動作を検証する。
- **BREAKING** アプリ、テスト、画面検査から egui と eframe の依存、専用アダプター、関連する vendor パッチを取り除く。

## Capabilities

### New Capabilities

- `kuc-desktop` — KUC ベースのデスクトップと文書・編集・チャット間の操作契約。

### Modified Capabilities

- `ui-interaction-test-patterns` — KUC の入力経路でボタンの識別、押下、解放と状態変化を検査する。

## Impact

対象は KatanA の UI、起動処理、依存定義、画面検査と配布検査。上流の公開 API を利用し、文書品質の追加改善は [v0.23.1 以降](../../project.md#移行ロードマップ) で追跡する。
