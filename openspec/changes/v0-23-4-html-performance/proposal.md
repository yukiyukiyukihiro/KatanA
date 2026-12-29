## Why

長文 HTML の初回描画で SVG の画像化に処理時間が集中した事例と、日本語の描画でピークメモリが増えた事例がある。KUC 移行後の実入力で、待ち時間とメモリを改善する。

## What Changes

- 初回描画の各段階、再表示、操作応答、ピークメモリを同じ条件で比較する。
- 変更後も Chrome との比較結果と操作の正しさを維持する。

## Capabilities

### New Capabilities

- `long-html-performance` — 長文 HTML の初回と再表示の負荷を制御する。

### Modified Capabilities

既存の受入基準は維持する。

## Impact

KatanA の画面表示と KRR の公開版。[KRR #174](https://github.com/yukiyukiyukihiro/katana-render-runtime/issues/174) と [#126](https://github.com/yukiyukiyukihiro/katana-render-runtime/issues/126) の入力を引き継ぐ。
