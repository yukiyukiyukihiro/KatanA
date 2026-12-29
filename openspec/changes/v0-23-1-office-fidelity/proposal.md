## Why

旧版の時間・メモリ検査では、Office 原本に対する見た目を採点していない。KUC に表示した結果に対して、欠けた要素と位置のずれを測る。

## What Changes

- DOCX、XLSX、PPTX の独立参照と比較し、表示が崩れる原因を描画と画面配置に切り分ける。
- 対象別のスコア、要素の欠落、位置の差を同時に判定する。

## Capabilities

### New Capabilities

- `office-reference-fidelity` — Office の表示を独立参照で評価する。

### Modified Capabilities

既存の受入基準は維持する。

## Impact

KatanA の配布版と比較検査、KDV の公開版。非公開原本やその画像は公開記録に含めない。
