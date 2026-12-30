## ADDED Requirements

### Requirement: WinGet 申請前のフォーク同期

The publisher SHALL fast-forward only the verified submission fork when it is strictly behind its upstream, and verify both tips before submission.

#### Scenario: 申請用フォークが上流より遅れている

- **WHEN** 未申請の版で配布物とマニフェストが一致し、提出者、フォーク、上流、既定ブランチと遅れだけの履歴を確認できる
- **THEN** 確認した上流コミットまで非強制で更新し、更新応答と再取得した両方の先端が一致した場合だけ重複確認へ進む
- **AND** 送信直前に登録済みまたは申請中と判明した版を送信しない

#### Scenario: 更新が不要な場合

- **WHEN** 同じ版が登録済みか申請中、または重複の有無が不明である
- **THEN** フォークを更新せず、申請もしない

#### Scenario: 上流と同期済みの場合

- **WHEN** 検証した上流とフォークの先端が同一である
- **THEN** 更新を行わず送信直前の重複確認へ進む

#### Scenario: 安全な同期を確認できない場合

- **WHEN** 独自の先行や分岐があるか、提出先の照合、状態の判定、更新または更新後の検証に失敗する
- **THEN** WinGet 申請を中止し、認証情報を含めずに同期前の状態と結果を記録する
- **AND** 他の配布先と製品公開の結果を保持する
