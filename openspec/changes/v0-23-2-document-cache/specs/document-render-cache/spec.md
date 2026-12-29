## ADDED Requirements

### Requirement: 再起動後の文書表示に検証済みの成果物を使う

The host SHALL reuse validated local Office, PDF and HTML artifacts across restarts and bound persistent storage independently of process memory.

#### Scenario: 別プロセスで同じ原本を開く

- **WHEN** アプリを終了し、同じ条件で再起動して文書を開く
- **THEN** 保存結果から初期表示と操作を復元し、対象の変換・描画を繰り返さないことを実行回数と表示内容で確認できる

#### Scenario: 古い結果や削除済みの結果を拒否する

- **WHEN** 入力や描画条件が変化した、保存が不完全、または利用者がキャッシュを消去した
- **THEN** 旧結果を一瞬も表示せず、正しい原本から再生成する。容量の上限と消去操作を維持する
