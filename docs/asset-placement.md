# データ・コードの配置

BrowserGameBase は **リポジトリ内モデル**を採用します。
このリポジトリ自体がゲーム開発テンプレートを兼ね、ユーザーは所定のフォルダに
ゲームロジック（Rust）と素材（画像・音声・ASCIIアート）を配置します。

## ディレクトリ構成

```
BrowserGameBase/
├─ engine/            # 基盤クレート。API本体（入力/描画/音声/ASCII）
│                     #   wasm-bindgen でブラウザ(JS)側と橋渡しする
├─ game/             # ★ユーザーが書くゲームロジック(Rust)。engine に依存
│   └─ src/lib.rs    #   Game トレイト（update/draw）を実装する
├─ web/              # Vite + Svelte ランタイム。
│   │                #   canvas 描画・WebAudio・キーボード入力を JS 側で担う
│   └─ public/assets/  # ★ユーザーの素材データ置き場
│       ├─ images/   #   画像 (.png / .jpg)
│       ├─ audio/    #   音声 (.mp3 / .ogg)
│       └─ ascii/    #   ASCIIアート素材 (.txt)
└─ pkg/              # wasm-pack のビルド出力（gitignore 対象）
```

## 役割分担

| 領域 | 誰が書く / 置く | 場所 |
|---|---|---|
| ゲームロジック | ユーザー（Rust） | `game/src/` |
| 画像素材 | ユーザー | `web/public/assets/images/` |
| 音声素材 | ユーザー | `web/public/assets/audio/` |
| ASCIIアート素材 | ユーザー | `web/public/assets/ascii/` |
| 基盤API・ランタイム | BrowserGameBase | `engine/`, `web/` |

## 素材の識別

素材は実ファイル名ではなく **論理キー**（例: `player.png` → `"player"`）で参照します。
キーはビルド時に `assets/` フォルダを自動スキャンして生成されるため、
ユーザーは**ファイルを置くだけ**で参照可能になります（手動登録は不要）。

詳細は [logical-keys.md](./logical-keys.md) を参照してください。

## サンプル素材・サンプルスクリプトの扱い

お手本として同梱するサンプル素材やサンプルコードは、次のルールを守って配置します。
ユーザーが実際の開発を始めたときに、サンプルが邪魔にならないようにするためです。

1. **専用フォルダにまとめる。** サンプルは `samples/<サンプル名>/` にまとめ、
   ユーザーの領域（`game/`・`web/public/assets/`）には置かない。
   （実素材・実コードにサンプルが混入したり、同名ファイルで衝突するのを防ぐ）
2. **サンプルだと分かるようにする。** フォルダ名や `README.md` で
   「これはサンプルである」ことを明示する。
3. **フォルダごと削除できるようにする。** サンプルはビルドや実行の必須要素にせず、
   `samples/` を丸ごと削除してもアプリが動く状態を保つ。

例: `samples/player-demo/` はサンプルのゲームコード（`game.rs`）とサンプル画像
（`assets/images/player.png`）を自己完結で持ち、試すときだけユーザー領域へコピーする。
