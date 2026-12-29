## Why

KMM のメタデータ、未解決の表示、AST 単位のコピーと局所編集には、複数の画面で再利用する部品が必要になる。

v0.23.0 では KUC の公開部品を使う。P0 の共通検査と P1 の KMM 表示用 DTO が整った後、KUC の部品では扱えない用途を P2 の検討対象にする。

## What Changes

- `katana-ui-widget` repositoryの分離計画を作る
- KUC 上で共有する表示部品の責務を定義する
- KMM metadata表示、unresolved target表示、copy/edit action、tab/toolbar、badge表示を候補にする
- KUC の入力、テーマ、レイアウトを再利用する
- `kcu` で見えている課題を踏まえ、KMMのmetadata/display DTOが固まる前にUI側だけを先走らせない

## Capabilities

### New Capabilities

- `katana-ui-widget` — KUC 上で共有するメタデータ表示と操作の範囲を決める

## Impact

- `katana-ui/src/widgets`: 分離候補の棚卸し
- `katana-ast-lint`: P0品質ゲート
- `katana-markdown-model`: P1 metadata/display DTO
- `katana-document-preview`: metadata表示やcopy/edit actionの共通部品利用
- `katana-language-editor`: editor toolbarやmetadata unresolved actionの共通部品利用
- `katana`: shell/chromeと汎用widgetの境界整理
