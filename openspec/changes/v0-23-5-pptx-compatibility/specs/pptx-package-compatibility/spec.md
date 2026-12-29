## ADDED Requirements

### Requirement: データ記述子を持つ PPTX を正しく表示する

KatanA MUST open supported valid PPTX packages with ZIP data descriptors and preserve existing rejection and resource limits.

#### Scenario: 長さが後続のデータ記述子にある

- **WHEN** 配布した Office ワーカーで正規の PPTX を開く
- **THEN** 期待したスライド数と内容を表示し、移動、再表示、終了が成功する

#### Scenario: 破損または制限超過がある

- **WHEN** 破損した文書や既存の上限を超える文書を開く
- **THEN** 誤ったプレビューを表示せず、原因を通知し、他の文書の操作を維持する
