# v0.23.5 PPTX の互換性

## Definition of Ready (DoR)

- [ ] v0.23.4 の公開版と採用した依存を確認する。公開可能な正規サンプルと既存の拒否例、報告原本の利用可否を記録する。

## Branch Rule

- 対象版の `release/v0.23.5` を共有し、各タスクの目的・担当・変更範囲・検証結果を記録する。
- コミットは関心事単位にする。Draft PR はリリース時に `master` 宛てに1件作る。

## 1. データ記述子を持つ PPTX を正しく表示する

- [ ] 1.1 データ記述子のある正規の PPTX と破損・上限超過の例を同じ配布ワーカーで再現する。
- [ ] 1.2 再現した不具合を所有箇所で修正し、公開 KDV と実アプリで表示、スライド移動、再表示、終了を検証する。
- [ ] 1.3 制限を維持した拒否結果と正規入力の合格を記録する。報告原本は結果を分け、未入手なら提供時の確認を担当者の別フォローアップに残す。

### Definition of Done (DoD)

- [ ] `.agents/workflows/openspec-delivery.md` に従い、自己レビュー・対象検査・証跡記録と、承認範囲での通常コミットを完了する。

---

## 2. User Review (Pre-Final Phase)

### Definition of Ready (DoR)

- [ ] 前提タスクの検証結果と作業中の差分を確認し、同じリリースブランチで変更範囲が競合しないことを確認する。

- [ ] 2.1 `scripts/screenshot` の実操作記録と計測結果を提示する。画像は説明用とし、合否は自動検査で判定する。
- [ ] 2.2 受けた指摘をこのファイルに記録し、個別に延期されたものを除いて対応する。指摘は対応後に `[/]` とする。本人による実機確認は公開後の任意のフォローアップとする。

### Definition of Done (DoD)

- [ ] `.agents/workflows/openspec-delivery.md` に従い、自己レビュー・対象検査・証跡記録と、承認範囲での通常コミットを完了する。

---

## KatanA CLI Entry Point

このリポジトリでは OpenSpec の実行入口として `./scripts/openspec` を使用すること。グローバルの `openspec` コマンドが見つからない場合でも未導入と判断してはならない。このラッパーは `bunx @fission-ai/openspec`、次に `npx @fission-ai/openspec` へフォールバックする。

このスキル内で `openspec ...` と書かれているコマンドは、リポジトリルートから `./scripts/openspec ...` として実行する。

## 3. Final Verification & Release Work

### Definition of Ready (DoR)

- [ ] 前提タスクの検証結果と作業中の差分を確認し、同じリリースブランチで変更範囲が競合しないことを確認する。

- [ ] 3.1 対象 Issue、版、依存関係とリリース許可を確認する
- [ ] 3.2 `.agents/workflows/impl-release.md` Phase 4 に従ってバージョンと日英の CHANGELOG を同期する。版更新コマンドは変更時に署名付きコミットを作る
- [ ] 3.3 `docs/coding-rules.ja.md` と `$self-review` で差分を確認し、Markdown を整形・検査する
- [ ] 3.4 通常の push で pre-push、readiness、preflight の成功を確認する
- [ ] 3.5 `$katana-create-pull-request` で `release/v0.23.5` から `master` への Draft PR を作成または更新する
- [ ] 3.6 `@codex review` と自己レビューを行い、全指摘に対応し各スレッドに返信して解決する
- [ ] 3.7 最新 HEAD の未対応指摘と P0/P1 がゼロであれば Ready にする
- [ ] 3.8 必須 CI と Release Readiness の成功を確認し、公開の承認範囲でマージする
- [ ] 3.9 Actions、GitHub Release、配布物、checksum、受入検査を確認する
- [ ] 3.10 実際に完了した Issue と OpenSpec を更新し、`$openspec-archive-change` で整理する
- [ ] 3.11 `$branch-hygiene` でローカルの状態を再確認する。リモートの削除には明示依頼が必要
