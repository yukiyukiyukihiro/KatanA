# v0.26.0 文書生成と翻訳

## Definition of Ready (DoR)

- [ ] v0.25.0 の公開版と採用した依存を確認する。生成・翻訳に必要な公開機能を確認する。

## Branch Rule

- 対象版の `release/v0.26.0` を共有し、各タスクの目的・担当・変更範囲・検証結果を記録する。
- コミットは関心事単位にする。Draft PR はリリース時に `master` 宛てに1件作る。

## 1. 生成結果と翻訳を確認して利用する

- [ ] 1.1 文書への挿入、新規作成、テンプレート生成に共通の確認画面を接続し、取消時と対象変更時に書き込まないことを確認する。
- [ ] 1.2 対象の英語メッセージ、原文の参照、翻訳失敗時の表示とキャッシュの無効化を検証する。
- [ ] 1.3 翻訳の繰り返しと原文の上書きを防ぎ、AI 無効時と英語表示時の挙動、旧 UI 依存ゼロを検証する。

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
- [ ] 3.5 `$katana-create-pull-request` で `release/v0.26.0` から `master` への Draft PR を作成または更新する
- [ ] 3.6 `@codex review` と自己レビューを行い、全指摘に対応し各スレッドに返信して解決する
- [ ] 3.7 最新 HEAD の未対応指摘と P0/P1 がゼロであれば Ready にする
- [ ] 3.8 必須 CI と Release Readiness の成功を確認し、公開の承認範囲でマージする
- [ ] 3.9 Actions、GitHub Release、配布物、checksum、受入検査を確認する
- [ ] 3.10 実際に完了した Issue と OpenSpec を更新し、`$openspec-archive-change` で整理する
- [ ] 3.11 `$branch-hygiene` でローカルの状態を再確認する。リモートの削除には明示依頼が必要
