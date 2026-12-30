# v0.22.56 の確認方法

## 申請・配布

- `python3 -B -m unittest discover -s scripts/release -p 'test_winget*.py'` と `python3 -B scripts/release/test-sync-external.py` でフォークの照合、更新の要否、競合時の停止、認証情報の非出力を検査する。
- `python3 -B -m unittest discover -s scripts/release -p test_check_openspec_phase_56.py` で公開前の完了印、未完了の保管、他の要件を変える保管を拒否することを確認する。
- マージ後は公開元とタグのコミット、3 OS の配布物とチェックサム、出所の証明を照合する。配布先ごとの記録と公開先を照合し、WinGet はフォークの状態と同期結果、申請と上流への登録を区別する。

## 依存の確認

- 本体、画面検査、描画計測のロックファイルで `just supply-chain` が成功した。デスクトップ連携と画面検査は同一の zbus 6.11.0 を使用する。
- KDV 0.5.23、KRR 0.4.29、KAL 0.7.1、Markdown モデル 0.2.7 とリンター 0.21.2 を公開レジストリから解決した。
- eframe と egui_kittest は 0.38.0 を維持した。0.38.1 を試すと egui-winit と egui-wgpu の同梱実装が解決対象から外れ、Windows のカーソルと描画サイズの補正を失う。generic-array 0.14.7 は crypto-common の完全一致制約による。
- macOS のパッケージ生成に使用する cargo-bundle 0.12.0 は小規模なアプリで同じコマンドを実行し、バンドルの生成先、実行ファイルと Info.plist を確認した。製品の確認は公開時の検査で行う。
