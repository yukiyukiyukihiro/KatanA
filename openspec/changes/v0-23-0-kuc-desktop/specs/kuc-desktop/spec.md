## ADDED Requirements

### Requirement: KUC がデスクトップの共通 UI を提供する

KatanA SHALL use KUC for window and surface integration, layout, theme, input dispatch and shared controls on macOS, Windows and Linux.

#### Scenario: 多数のタブで全画面と通常表示を切り替える

- **WHEN** 13 タブを復元し、表示倍率、分割幅、ウィンドウの大きさを変えて操作する
- **THEN** ツールバー、タブ移動、サイドバーと右端の 7 操作は表示範囲内に収まり、描画された位置で対象操作が一度だけ実行される
- **AND** テーマ、フォーカス、選択したタブと既存の設定が保たれる

### Requirement: 閲覧、編集、チャットの状態を正しく引き継ぐ

KatanA SHALL present KDV document frames and exports, KLE editing operations and KCU chat state through the shared KUC surface.

#### Scenario: 文書を編集してプレビューを切り替える

- **WHEN** Markdown を編集し、検索、置換、元に戻す、やり直す、保存、再読込を行い、描画中に別タブへ切り替える
- **THEN** 同一文書の最新の編集結果だけがプレビューに反映され、選択とスクロールが同期する
- **AND** HTML、画像、図表、PDF、Office は対応する操作と出力を維持し、閉じたタブの処理は終了する

#### Scenario: 入力先を切り替える

- **WHEN** エディタとチャットで日本語の変換中表示、取消、確定を行い、カラー絵文字を入力する
- **THEN** 確定した文字だけがフォーカス先に一度だけ入り、取消で文書や履歴を変更しない
- **AND** 入力欄、チャット履歴とプレビューのカラー絵文字を欠落なく描画する

#### Scenario: AI が未設定の場合

- **WHEN** プロバイダーを設定せずに起動する
- **THEN** 閲覧、編集、保存ができ、送信できないことがチャットに表示される

### Requirement: egui 依存を除去する

The application, test and screenshot builds MUST have no direct or transitive dependency on egui, eframe, epaint or egui-specific adapters.

#### Scenario: 配布と検査の依存を照合する

- **WHEN** 全対応 OS の依存グラフ、機能、manifest、ロックファイル、ソースと vendor パッチを検査する
- **THEN** egui 系パッケージや専用アダプターの有効化、旧イベントループ、旧パッチが一つでも残れば検査に失敗する
- **AND** 旧 UI を使わずに実アプリと画面検査が起動し、実入力の回帰試験に合格する
