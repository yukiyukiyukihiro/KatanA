## ADDED Requirements

### Requirement: Office の表示を独立参照で評価する

Each Office comparison MUST score at least 95 against its independent reference and satisfy the recorded geometry and missing-element limits.

#### Scenario: 複数ページを含む原本を比較する

- **WHEN** DOCX、XLSX、PPTX を固定した条件で表示する
- **THEN** 文字、書体、罫線、結合セル、改ページ、図形、表、画像、グラフのうち対象となる要素の有無と位置を照合する

#### Scenario: 採点対象の一部しか測れていない

- **WHEN** 点数が 95 未満、要素が欠落、配置が許容差外、または結果が欠測している
- **THEN** どの原本のどの箇所が不合格かを記録し、全体を合格にしない
