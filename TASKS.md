# TASKS

BrowserGameBase の開発タスク管理。

---

## 実装予定

### 環境・雛形
- [ ] `engine/` クレートを初期化（wasm-bindgen 依存、`Game` トレイト定義）
- [ ] `game/` クレートを初期化（`engine` に依存、サンプル `MyGame` 実装）
- [ ] `web/` に Vite + Svelte 雛形を作成（`npm create vite@latest`）
- [ ] wasm ビルド → web 読み込みの導線を接続（wasm-pack 出力を web から import）
- [ ] `.gitignore` 整備（`pkg/`, `target/`, `node_modules/` など）

### コア機能（engine API）
- [ ] キーボード入力の取得（`key_pressed` 等）
- [ ] 画像描画（`draw_image`、canvas 経由）
- [ ] 文字描画（`draw_text`）
- [ ] 音声出力（`play_sound`、WebAudio 経由）
- [ ] ASCIIアートの表示（`draw_ascii`）
- [ ] ASCIIアートの生成・加工（画像 → ASCII 変換など）

### 素材システム
- [ ] `assets/` 自動スキャンによる manifest 生成の仕組み
- [ ] 論理キーによる素材解決とプリロード
- [ ] 未登録キー時の明示的エラー（近似候補の提示）

### 開発体験
- [ ] Tailscale を用いた外部アクセス設定（Vite `server.host`）
- [ ] デバッグ機能（エラーログ出力・エラー箇所の特定支援）

### ドキュメント
- [x] 開発環境セットアップ手順（docs/SETUP.md）
- [x] データ・コードの配置（docs/asset-placement.md）
- [x] 機能の呼び出しスタイル（docs/api-call-style.md）
- [x] 素材の論理キー参照（docs/logical-keys.md）
- [ ] engine API リファレンス（実装確定後）

---

## 保留

- [ ] 3D 表示への拡張（まず 2D を優先）
- [ ] 音声の形式フォールバック（mp3/ogg 併存時の扱い）の仕様確定
- [ ] engine のライブラリ配布モデル（crates.io 公開）は将来検討

---

## 完了

- [x] 開発環境の構築（Rust 1.97.1 / wasm32 ターゲット / Node.js 24.18.0 / wasm-pack 0.15.0）
- [x] アーキテクチャ方針の決定（リポジトリ内モデル・論理キー・自動スキャン）
- [x] 設計ドキュメント一式の作成（SETUP / 配置 / 呼び出し / 論理キー）
