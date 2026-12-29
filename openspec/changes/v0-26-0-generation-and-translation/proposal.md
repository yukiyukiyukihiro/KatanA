## Why

v0.26.0 は v0.25.0 のチャットと確認操作を活用し、文書の生成と実行時の英語メッセージの翻訳を提供する。

## What Changes

- 現在の文書への挿入、新規 Markdown ファイルの作成、テンプレートからの生成に共通の確認操作を設ける。
- 動的な英語メッセージに翻訳を表示し、原文の参照と失敗時の原文表示を維持する。

## Capabilities

### New Capabilities

- `local-llm-document-generation` — 書き込み前のレビューを含む文書生成。
- `dynamic-translation-overlay` — 対象を限定した動的翻訳。

### Modified Capabilities

既存の静的な多言語表示と保存の契約を維持する。

## Impact

KUC・KCU の表示、KLE への挿入、ファイル作成、翻訳結果の管理。
