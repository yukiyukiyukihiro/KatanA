## Context

KatanA の既存部品を KUC に移す際、文書に固有の表示と、共通の入力・描画を分ける。

ただしUI widget分離をKMMより先に進めると、metadata表示、unresolved target、AST単位copy/editの表示DTOが固まる前にUI側の型が先行する。`kcu` で見えている課題も踏まえ、P2としてP0/P1後に境界を確定する。

## Goals

- KUC の部品を利用し、KMM に関わる表示の重複を防ぐ。
- metadata表示、unresolved target表示、AST単位copy/edit actionを共有できるようにする。
- kdp/kle/KatanAが同じUI部品を使えるようにする。
- P0 `katana-ast-lint` の品質ゲートを前提にする。
- P1 KMMのmetadata/display DTOと整合するUI境界にする。

## Non-Goals

- egui widgetをそのまま移植すること。
- KatanA chrome全体をこのrepoへ移すこと。
- KMM文書モデルやmetadata schemaをUI widget repoへ持たせること。
- KMMより先にUI widgetの表示型を固定すること。

## Decisions

### KUC の部品を優先する

v0.23.0 の刷新は KUC の公開部品で進める。後続の `katana-ui-widget` の検討は独立して扱い、別の UI 基盤や egui 互換層を追加しない。

### P2 Extraction

`katana-ui-widget` はP2とする。P0 `katana-ast-lint` で品質ゲートを揃え、P1 KMMでmetadata/display DTOを定義した後に、UI部品の責務を確定する。

### Model-neutral Inputs

UI widgetはKMMやkdpの内部型を直接持たない。表示に必要なlabel、state、action descriptorなどの小さいDTOを受け取る。

### Extraction Order

最初の対象はmetadata/unresolved表示、copy/edit affordance、tab/toolbar、badge表示にする。KatanA shell固有のwindow/chromeは対象外にする。

### kcu Lessons

`kcu` で見えている課題は分離前の入力として扱う。ここでは詳細実装に踏み込まず、責務境界、DTO、品質ゲートに反映する。
