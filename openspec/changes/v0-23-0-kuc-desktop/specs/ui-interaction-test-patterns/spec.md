## MODIFIED Requirements

### Requirement: UI インタラクションテストはポインターイベントを使ってボタンクリックを simulate する

統合テストは KUC の実入力経路に、ボタンの描画範囲に対する押下と解放を順に送ること（SHALL）。アクションを直接呼んだ結果だけでクリックの成功を判定しない。

#### Scenario: Split 方向トグルボタンのクリック simulate

- **WHEN** 左右分割のタブで `⇕` の中央に押下と解放を送り、次の描画を待つ
- **THEN** 分割方向が `Vertical` に変わり、もう一度クリックすると元に戻る

#### Scenario: Pane Order トグルボタンのクリック simulate

- **WHEN** エディタが先頭のタブで `📄|👁` の中央に押下と解放を送る
- **THEN** ペインの順序が `PreviewFirst` に変わる

### Requirement: UI ボタンは一意に特定できる ID を持たなければならない

KUC 上のボタンは、表示言語に依存しない識別子と検索可能なラベルを持つこと（SHALL）。

#### Scenario: ボタンラベルで検索可能

- **WHEN** 分割表示中のタブで `split-dir-toggle` と表示ラベル `⇕` を検索する
- **THEN** それぞれ同じ操作対象を一つだけ取得できる
