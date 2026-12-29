## MODIFIED Requirements

### Requirement: Provider implementations remain isolated from editor workflows

The system SHALL delegate transport, provider registration and chat state to the public client, provider adapters and KCU while keeping workspace and editor modules independent of provider-specific details.

#### Scenario: Register a new provider adapter

- **WHEN** 新しいプロバイダーを登録する
- **THEN** ワークスペースとエディタを変更せずに設定から利用でき、KatanA の画面はベンダー SDK を直接呼ばない

#### Scenario: 文書からチャットを開始する

- **WHEN** チャットまたは修正要求を組み立てる
- **THEN** 対象の URI、内容、カーソル位置と診断を共通の文書コンテキストとして渡し、KCU が履歴と送受信の状態を管理する
