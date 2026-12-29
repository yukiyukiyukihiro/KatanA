## MODIFIED Requirements

### Requirement: AI requests are routed through a provider abstraction

The system SHALL route normalized generation requests through the selected provider using the public ACP client contract and return provider-independent results or errors.

#### Scenario: Invoke the selected provider

- **WHEN** 選択したプロバイダーに対して文書の文脈を含む要求を送る
- **THEN** アダプターが ACP の公開契約に従って要求を渡し、呼び出し元は共通形式の応答またはエラーを受け取る

#### Scenario: 接続先が利用できない

- **WHEN** 設定したプロバイダーへの接続に失敗する
- **THEN** エラーを表示し、開いた文書や保存状態を変えずに編集を継続できる
