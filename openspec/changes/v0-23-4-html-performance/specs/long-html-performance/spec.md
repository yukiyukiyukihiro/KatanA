## ADDED Requirements

### Requirement: 長文 HTML の初回と再表示の負荷を制御する

The host MUST meet the existing HTML performance and visual thresholds for the same inputs, including long SVG-heavy pages and Japanese text.

#### Scenario: HTML の読込中に画像へ移動して戻る

- **WHEN** 長文の初回表示中に PNG を開いて HTML に戻る
- **THEN** 正しい文書を操作でき、初回の SVG 処理時間、再表示時間、ピークメモリと終了後の保持量を比較できる

#### Scenario: 描画の省略を検出する

- **WHEN** 最適化後に画像・目次・スクロール・入力の既存検査を実行する
- **THEN** 対象の欠測や画像・操作基準の低下を拒否し、既存の 99 点対象は各 99 点以上を保つ
