# TASKS

BrowserGameBase の開発タスク管理。

---

## 実装予定

### コア機能（engine API）
- [~] キーボード入力の取得（`key_pressed`）… 最小キー(矢印/Space)のみ。順次拡張
- [x] 画像描画（`draw_image`、canvas 経由）… 未ロード時プレースホルダ表示
- [x] 文字描画（`draw_text`）
- [~] 音声出力（`play_sound`、`Audio` 経由）… 暫定実装。WebAudio 化は今後
- [x] ASCIIアートの表示（`draw_ascii`、等幅描画）
- [ ] ASCIIアートの生成・加工（画像 → ASCII 変換など）

### 素材システム
- [ ] `assets/` 自動スキャンによる manifest 生成の仕組み
- [ ] 論理キーによる素材解決とプリロード（現状は都度ロード＋キャッシュ）
- [ ] 未登録キー時の明示的エラー（近似候補の提示）

### 開発体験
- [x] Tailscale を用いた外部アクセス設定（Vite `server.host: true`）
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
- [x] Cargo ワークスペースと `engine/` クレート初期化（`Game` トレイト・`Key`・各 API）
- [x] `game/` クレート初期化（`engine` 依存、サンプル `MyGame` 実装）
- [x] `web/` に Vite + Svelte 雛形を作成（手動構成）
- [x] wasm ビルド → web 読み込みの導線接続（`runtime.js` の `host` ブリッジ）
- [x] `.gitignore` 整備（`target/` `pkg/` `node_modules/` など）
- [x] ビルド・起動の動作検証（`wasm-pack build` / `vite build` / dev サーバ配信）
- [x] ブラウザ実機での動作確認（画像描画・文字・矢印キー操作を端末/Tailscale経由で目視）
- [x] 開発サーバの起動・外部アクセス手順のドキュメント化（docs/dev-server.md）

> 凡例: `[x]` 完了 / `[~]` 部分実装 / `[ ]` 未着手
