## Why

ZIP のローカルヘッダーに長さを持たない PPTX で読込失敗が報告された。上流の対応後も、報告原本での結果と公開可能な入力での結果を分けて追跡する。

## What Changes

- 正規のデータ記述子を持つ PPTX を実配布版で開き、表示、スライド移動と終了まで確認する。
- 破損や制限超過を検出する既存の保護を維持する。

## Capabilities

### New Capabilities

- `pptx-package-compatibility` — データ記述子を持つ PPTX を正しく表示する。

### Modified Capabilities

既存の受入基準は維持する。

## Impact

KatanA と Office ワーカー。[KDV #67](https://github.com/yukiyukiyukihiro/katana-document-viewer/issues/67) の完了範囲と原本の確認状況を区別する。
