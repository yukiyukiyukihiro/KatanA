## Why

同じ文書を毎回変換すると、アプリを再起動するたびに待ち時間が発生する。変更のないローカル文書について、検証済みの描画結果を次回も使う。

## What Changes

- Office、PDF、HTML の再利用対象、無効化、容量上限、破損時の扱いを定める。
- DOCX と PPTX の変換用一時領域を引き続き終了時に削除し、再利用する成果物だけを別に管理する。

## Capabilities

### New Capabilities

- `document-render-cache` — 再起動後の文書表示に検証済みの成果物を使う。

### Modified Capabilities

- `desktop-release-integrity` — 一時領域の回収と再起動後の再利用を分離する。

## Impact

KatanA の保存・削除操作、KDV と KRR の公開 API。HTML の復元は [KRR #106](https://github.com/yukiyukiyukihiro/katana-render-runtime/issues/106) と照合する。
