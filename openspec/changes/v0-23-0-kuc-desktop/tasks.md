# v0.23.0 KUC への刷新

## Definition of Ready (DoR)

- [ ] v0.22.55 の公開版と採用した依存を確認する。新しい UI の検証には実際の文書と入力経路を使う。

## Branch Rule

- 対象版の `release/v0.23.0` を共有し、各タスクの目的・担当・変更範囲・検証結果を記録する。
- コミットは関心事単位にする。Draft PR はリリース時に `master` 宛てに1件作る。

## 1. 現行の操作と依存の確認

- [ ] 1.1 KUC、KDV、KLE、KCU の最新公開版を一緒に解決し、利用機能、各 OS の起動経路、不足する API を記録する。
- [ ] 1.2 アプリ、画面検査、テスト、vendor の egui 系依存を列挙し、移行先と既存の回帰試験を対応付ける。
- [ ] 1.3 既存の表示範囲、入力、応答、メモリ、終了の基準と、設定・タブの復元用データを保存する。

### Definition of Done (DoD)

- [ ] `.agents/workflows/openspec-delivery.md` に従い、自己レビュー・対象検査・証跡記録と、承認範囲での通常コミットを完了する。

## 2. KUC で画面と操作を統合

### Definition of Ready (DoR)

- [ ] 前提タスクの検証結果と作業中の差分を確認し、同じリリースブランチで変更範囲が競合しないことを確認する。

- [ ] 2.1 ウィンドウ、イベント、フォーカス、テーマ、メニュー、ファイル選択、タブ、分割表示を KUC に移す。
- [ ] 2.2 KDV で文書の表示、スクロール、図表、ページ・シート移動、出力と処理の取消を検証する。
- [ ] 2.3 KLE で選択、検索・置換、編集履歴、保存、診断を接続し、プレビューとの世代同期を検証する。
- [ ] 2.4 KCU でチャットの下書き、履歴、添付、未設定時の操作制御を接続し、文書と入力が混ざらないことを確認する。
- [ ] 2.5 実際の入力経路で IME の変換中表示、確定、取消、カラー絵文字、キーボード操作、ドラッグを検証する。

### Definition of Done (DoD)

- [ ] `.agents/workflows/openspec-delivery.md` に従い、自己レビュー・対象検査・証跡記録と、承認範囲での通常コミットを完了する。

## 3. 旧 UI の撤去と回帰検査

### Definition of Ready (DoR)

- [ ] 前提タスクの検証結果と作業中の差分を確認し、同じリリースブランチで変更範囲が競合しないことを確認する。

- [ ] 3.1 画面検査を KUC に移し、タブ 13 件、全画面、複数倍率、既存の入力シナリオと文書の応答・メモリ検査を通す。
- [ ] 3.2 egui、eframe、epaint、専用機能・アダプター、関連パッチと vendor の実装を除去し、各ロックファイルを更新する。
- [ ] 3.3 全対応 OS で cargo tree と cargo metadata を使い、本体・検査・テストの直接および推移的な旧依存を CI で拒否する。旧依存の混入で失敗する負例を通す。
- [ ] 3.4 macOS・Windows・Linux の実アプリで起動、編集、プレビュー、チャット、終了、再起動を確認し、従来の全品質検査を通す。

### Definition of Done (DoD)

- [ ] `.agents/workflows/openspec-delivery.md` に従い、自己レビュー・対象検査・証跡記録と、承認範囲での通常コミットを完了する。

---

## 4. User Review (Pre-Final Phase)

### Definition of Ready (DoR)

- [ ] 前提タスクの検証結果と作業中の差分を確認し、同じリリースブランチで変更範囲が競合しないことを確認する。

- [ ] 4.1 `scripts/screenshot` の実操作記録と計測結果を提示する。画像は説明用とし、合否は自動検査で判定する。
- [ ] 4.2 受けた指摘をこのファイルに記録し、個別に延期されたものを除いて対応する。指摘は対応後に `[/]` とする。本人による実機確認は公開後の任意のフォローアップとする。

### Definition of Done (DoD)

- [ ] `.agents/workflows/openspec-delivery.md` に従い、自己レビュー・対象検査・証跡記録と、承認範囲での通常コミットを完了する。

---

## KatanA CLI Entry Point

このリポジトリでは OpenSpec の実行入口として `./scripts/openspec` を使用すること。グローバルの `openspec` コマンドが見つからない場合でも未導入と判断してはならない。このラッパーは `bunx @fission-ai/openspec`、次に `npx @fission-ai/openspec` へフォールバックする。

このスキル内で `openspec ...` と書かれているコマンドは、リポジトリルートから `./scripts/openspec ...` として実行する。

## 5. Final Verification & Release Work

### Definition of Ready (DoR)

- [ ] 前提タスクの検証結果と作業中の差分を確認し、同じリリースブランチで変更範囲が競合しないことを確認する。

- [ ] 5.1 対象 Issue、版、依存関係とリリース許可を確認する
- [ ] 5.2 `.agents/workflows/impl-release.md` Phase 4 に従ってバージョンと日英の CHANGELOG を同期する。版更新コマンドは変更時に署名付きコミットを作る
- [ ] 5.3 `docs/coding-rules.ja.md` と `$self-review` で差分を確認し、Markdown を整形・検査する
- [ ] 5.4 通常の push で pre-push、readiness、preflight の成功を確認する
- [ ] 5.5 `$katana-create-pull-request` で `release/v0.23.0` から `master` への Draft PR を作成または更新する
- [ ] 5.6 `@codex review` と自己レビューを行い、全指摘に対応し各スレッドに返信して解決する
- [ ] 5.7 最新 HEAD の未対応指摘と P0/P1 がゼロであれば Ready にする
- [ ] 5.8 必須 CI と Release Readiness の成功を確認し、公開の承認範囲でマージする
- [ ] 5.9 Actions、GitHub Release、配布物、checksum、受入検査を確認する
- [ ] 5.10 実際に完了した Issue と OpenSpec を更新し、`$openspec-archive-change` で整理する
- [ ] 5.11 `$branch-hygiene` でローカルの状態を再確認する。リモートの削除には明示依頼が必要
