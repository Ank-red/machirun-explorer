# 更新履歴

## [1.1.1] - 2027-01-02

### 🐛 修正

- 狭い画面での地図検索や地点選択の操作性と出発地・目的地変更時の経路更新を改善 ([`903caea`](https://github.com/Ank-red/machirun-explorer/commit/903caea))
- 設定画面のショートカット開閉やテーマ切替・更新中の誤閉鎖防止・通知表示の動作を修正 ([`8e7b534`](https://github.com/Ank-red/machirun-explorer/commit/8e7b534))

## [1.1.0-pre.1] - 2026-12-31

### 🛠️ 変更・改善

- アプリ全体の画面デザインを刷新し狭い画面でも地図パネルをドロワーで開閉できるよう改善 ([`78b97c4`](https://github.com/Ank-red/machirun-explorer/commit/78b97c4))

### 🐛 修正

- 画面表示の安全設定と現在地受信の安定性を高め上部バーの重複表示を統合 ([`8734b70`](https://github.com/Ank-red/machirun-explorer/commit/8734b70))

## [1.0.4-pre.8] - 2026-12-28

### 🛠️ 変更・改善

- 複数アプリの同時起動時も座標受信のポート競合が起きないよう空きポート自動割当に対応 ([`e03ee25`](https://github.com/Ank-red/machirun-explorer/commit/e03ee25))

## [1.0.4-pre.7] - 2026-12-26

### 🐛 修正

- 自動更新時のバージョン照合と適用失敗時の再開案内を追加 ([`fd91aea`](https://github.com/Ank-red/machirun-explorer/commit/fd91aea))

## [1.0.4-pre.6] - 2026-12-24

### 🐛 修正

- 地図閲覧時の位置判定やテレポート時の追従安定性を改善 ([`43cf382`](https://github.com/Ank-red/machirun-explorer/commit/43cf382))

## [1.0.4-pre.5] - 2026-12-24

### 🐛 修正

- 高頻度の位置入力時の速度更新と混在バンドル中継時の不要データ除去を修正 ([`7f8ea99`](https://github.com/Ank-red/machirun-explorer/commit/7f8ea99))

## [1.0.4-pre.4] - 2026-12-24

### 🐛 修正

- 通信共有の認証強化と経路端点解決および姿勢情報の伝播に対応 ([`18e2d55`](https://github.com/Ank-red/machirun-explorer/commit/18e2d55))

## [1.0.4-pre.3] - 2026-12-24

### 🛠️ 変更・改善

- @ankred/toolkit-machirun を最新 prime 版へ更新 ([`7b9c3d5`](https://github.com/Ank-red/machirun-explorer/commit/7b9c3d5))

## [1.0.4-pre.2] - 2026-12-23

### 🛠️ 変更・改善

- ロゴとアプリの既定テーマカラーを新しい配色に刷新 ([`ac6021b`](https://github.com/Ank-red/machirun-explorer/commit/ac6021b))
- 使い方ガイドとソフトウェア情報を設定ダイアログ内へ一本化 ([`86cf678`](https://github.com/Ank-red/machirun-explorer/commit/86cf678))

### 🐛 修正

- 画面の縦スクロールが効かなくなる不具合を修正 ([`210963b`](https://github.com/Ank-red/machirun-explorer/commit/210963b))

## [1.0.4-pre.1] - 2026-12-23

### 🛠️ 変更・改善

- キーボード操作の統一と画面構造・数値整列・フォーカス表示を改善 ([`c3473f7`](https://github.com/Ank-red/machirun-explorer/commit/c3473f7))

## [1.0.3] - 2026-12-23

### 🐛 修正

- アプリから開けるフォルダと報告書ファイルの範囲を許可済みの保存先のみに制限 ([`4b18851`](https://github.com/Ank-red/machirun-explorer/commit/4b18851))

## [1.0.2] - 2026-12-23

### 🛠️ 変更・改善

- 地図の背景切替と表示範囲の制限および鉄道路線絞り込みに対応 ([`c5ba1c9`](https://github.com/Ank-red/machirun-explorer/commit/c5ba1c9))
- 共通設定画面と等幅フォントを導入し画面上部の表示と操作を整理 ([`d3335ba`](https://github.com/Ank-red/machirun-explorer/commit/d3335ba))

## [1.0.1] - 2026-12-23

### 🛠️ 変更・改善

- 情報画面に新しいロゴ画像を表示するよう変更 ([`0c391cd`](https://github.com/Ank-red/machirun-explorer/commit/0c391cd))

### 🐛 修正

- 受信設定が初期値に戻る不具合を直し複数アプリ共有受信と競合通知およびヘッダーロゴに対応 ([`6e2d172`](https://github.com/Ank-red/machirun-explorer/commit/6e2d172))
- 立体空間パネルの更新が停止する不具合を修正 ([`3e0fac6`](https://github.com/Ank-red/machirun-explorer/commit/3e0fac6))

### 🗑️ 削除

- 旧単独配布サイト構成を撤去し配布先案内を統一 ([`96c0389`](https://github.com/Ank-red/machirun-explorer/commit/96c0389))

## [1.0.0] - 2026-12-22

### 🛠️ 変更・改善

- 画面上部の地図案内をクラウド地図の自動読込仕様へ更新 ([`8682f69`](https://github.com/Ank-red/machirun-explorer/commit/8682f69))

### 🐛 修正

- 地図閲覧と検索時の動作が重くなる問題を改善 ([`5a01720`](https://github.com/Ank-red/machirun-explorer/commit/5a01720))
- 長い組織名や入力項目が画面枠からはみ出す問題を修正 ([`12cfd69`](https://github.com/Ank-red/machirun-explorer/commit/12cfd69))
- 立体空間パネルの方位補正連携と文字切れおよび起動待機を改善 ([`9437cc6`](https://github.com/Ank-red/machirun-explorer/commit/9437cc6))
- 報告書の宛先と受付印の重なりや長文の途切れを修正 ([`433720a`](https://github.com/Ank-red/machirun-explorer/commit/433720a))

## [1.0.0-pre.4] - 2026-12-22

### 🐛 修正

- 地図の手動更新時に最新のクラウド地図を再取得するよう改善 ([`8604403`](https://github.com/Ank-red/machirun-explorer/commit/8604403))

## [1.0.0-pre.3] - 2026-12-21

### 🛠️ 変更・改善

- 地図の検索やカテゴリ絞り込み・進行方向追従・交通機関の経路案内・自動方位補正に対応 ([`15b18ac`](https://github.com/Ank-red/machirun-explorer/commit/15b18ac))
- 同梱の日本語フォントへ統一し不要な外部読み込みを除去 ([`11a5013`](https://github.com/Ank-red/machirun-explorer/commit/11a5013))
- クラウド地図の自動読込とシンプルな操作画面へ改修 ([`b6dd498`](https://github.com/Ank-red/machirun-explorer/commit/b6dd498))

### 🐛 修正

- 施設検索結果のキー重複を修正 ([`4cf0acb`](https://github.com/Ank-red/machirun-explorer/commit/4cf0acb))

## [1.0.0-pre.1] - 2026-12-20

### ✨ 追加

- 調査報告書作成・Discord出力・地図閲覧・簡略VR表示・自動更新を備えた初期実装を追加 ([`e8509a8`](https://github.com/Ank-red/machirun-explorer/commit/e8509a8))
