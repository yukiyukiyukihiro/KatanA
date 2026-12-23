## Why

macOS の全画面表示でプレビュー右端の操作ボタンが見切れる。HTML では速い縦スクロールの入力に表示が追いつかない。

## What Changes

- パネルの確保幅と操作領域を一致させる。通常表示と全画面の切替時も右端で操作できるようにする。
- HTML 上の縦スクロール入力を重複、取りこぼし、余分な遅延なくブラウザーへ渡す。

## Capabilities

### New Capabilities

なし。

### Modified Capabilities

- `workspace-shell` で右のボタン配置を検証する。
- `html-file-preview` で縦スクロールの応答を検証する。

## Impact

katana-ui の配置と入力処理、実入力と描画の回帰試験。KDV と KRR が保持する表示状態と描画契約は維持する。
