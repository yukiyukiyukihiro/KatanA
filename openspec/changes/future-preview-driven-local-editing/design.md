## Context

この将来計画は v0.23.0 の KUC 移行を前提とする。文書の閲覧を中心に、KDV が返す選択対象から必要な箇所だけを開いて修正できるようにする。

KUC で入力を受け取り、KLE が該当するソース範囲を編集する。既存の入力処理と履歴を活用する。

## Goals

- Rendered preview node から局所編集 session を開始できる。
- Adapter が返す editable metadata を通じて、KatanA UI と parser/vendor/rendering internals を疎結合に保つ。
- Local edit commit を source range patch として in-memory Markdown buffer に反映し、既存の dirty/save semantics を維持する。
- Paragraph、heading、fenced code、Mermaid、Draw.io、math、table、link、image の主要編集を扱える。
- Source panel は read-only inspector を基本にし、明示的な fallback source-edit mode と区別する。

## Non-Goals

- Typora と同等の full WYSIWYG editor を実装すること。
- 全 Markdown 文法を inline で常時編集可能にすること。
- 局所編集用の入力基盤を独自に実装すること。
- WebView、React、DOM runtime を導入すること。
- KDV の公開 API を経由せず、描画の内部実装へ直接依存すること。
- Linter、AI provider、workspace shell の contract を変更すること。

## Decisions

### Editable Node Descriptor

Preview adapter は `EditableNodeDescriptor` 相当の DTO を返します。Descriptor には stable node id、node kind、source range、display label、current source snippet、supported edit commands、rendered hit rect identity を含めます。KatanA UI は descriptor と command だけを扱い、parser node や vendor widget state を保持しません。

### Source Range Patch Engine

Commit は Markdown buffer への source range patch として扱います。Patch には target source range、expected original text または source snapshot hash、replacement text、edit command kind を含めます。Commit 時に range が stale になっていないことを検証し、成功時だけ buffer を更新して dirty にします。

### Block-Level First, Inline Where Stable

初期の主対象は paragraph、heading、fenced code、diagram、math、table など block-level node です。Link や image は preview action から URL / alt text / title を編集する局所 UI とし、複雑な inline cursor editing は full WYSIWYG とみなして避けます。

### Source Inspector By Default

Source code panel は read-only inspector を基本とします。ユーザーが raw Markdown 全体を直接編集する必要がある場合は、明示的に fallback source-edit mode を開きます。Fallback を残す場合でも、通常の preview-driven local edit flow と dirty/save semantics を共有します。

### Adapter Owns Hit Testing Metadata

Rendered rect と source range の対応は adapter の責務です。UI は pointer event や keyboard action から adapter-provided hit-test metadata を参照し、選択された editable descriptor に対して edit surface を開きます。

## Risks / Trade-offs

- **Risk: stale source ranges** - AI update、external reload、fallback source edit により range が古くなる可能性がある。Expected original text と buffer snapshot hash で検証し、失敗時は再選択を求める。
- **Risk: malformed Markdown after patch** - 局所 patch が Markdown 構造を壊す可能性がある。Commit 前後で parser validation と preview fallback を行い、失敗時は buffer 更新を行わない。
- IME とカーソルの処理が重複しやすい。局所編集は KUC の入力部品と KLE の選択・履歴を使い、文書全体を編集する画面の複製を避ける。
- **Trade-off: source inspector is less powerful by default** - 直接 source を常時編集する体験は弱くなる。代わりに view-first の主体験と source safety を優先し、明示的 fallback を残す。
