## MODIFIED Requirements

### Requirement: ローカル文書の再表示

The application SHALL keep DOCX and PPTX conversion workspaces session-local and reuse separately validated rendering artifacts across launches.

#### Scenario: 同じ文書を開き直す場合

- **WHEN** ローカルの DOCX または PPTX を同じ起動中に再び開く
- **THEN** 原本と変換条件が一致すれば、非公開の一時領域に保存した変換結果を再利用できる
- **AND** 原本の更新時は再変換し、アプリの通常終了時には一時領域を削除する

#### Scenario: アプリ内更新で再起動する場合

- **WHEN** 変換結果を使用中に更新用プログラムの起動に成功する
- **THEN** アプリの終了前にプレビューの処理を取り消し、通常終了時と同じ手順で一時領域の変換結果を削除する
- **AND** 更新用プログラムの起動に失敗したときは、開いているタブと変換結果を引き続き利用できる

#### Scenario: 一時保存が利用できない場合

- **WHEN** 保存先の初期化や容量確保に失敗した場合、または保存内容が破損している場合
- **THEN** 変換元の一致を維持したまま通常の変換を行い、取消やワーカーの異常を成功扱いしない
- **AND** リモートの文書、PDF、XLSX にはこの一時保存を使用しない

#### Scenario: 別の起動で検証済みの描画結果を使う

- **WHEN** 通常終了または更新後に、同じローカル文書を開く
- **THEN** 削除済みの作業領域には依存せず、入力と描画条件が一致する永続キャッシュだけを再利用する
- **AND** 失効時には原本から再生成し、利用者の消去操作で永続キャッシュも削除する
