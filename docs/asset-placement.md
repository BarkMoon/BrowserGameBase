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

1. **各フォルダ直下の `samples/` に置く。** サンプルは、それが属する種別の
   フォルダ直下に `samples/` サブフォルダを作ってまとめる。ユーザーは種別ごとに
   `samples/` を消すだけで一括削除できる。
   - 画像: `web/public/assets/images/samples/`
   - 音声: `web/public/assets/audio/samples/`
   - ASCII: `web/public/assets/ascii/samples/`
   - コード: `game/src/samples/`
2. **サンプルと分かる名前にする。** ファイル名は衝突しにくいよう `sample_` を
   接頭辞に付ける（例: `player.png` ではなく `sample_player.png`）。ユーザーが
   使いそうな名前をサンプルが占有しないようにするため。
3. **フォルダごと削除できるようにする。** サンプルはビルドや実行の必須要素にせず、
   各 `samples/` を削除してもアプリが動く状態を保つ。
   コードのサンプル（`game/src/samples/`）は `mod` 宣言で参照せず、
   ビルド対象に含めない（`game/src/lib.rs` から独立させる）。

サンプル画像を `images/samples/sample_player.png` に置いた場合、論理キーは
フォルダを含めた `"samples/sample_player"` になる（[logical-keys.md](./logical-keys.md) 参照）。

例: `game/src/samples/player_demo.rs`（サンプルのゲームコード）と
`web/public/assets/images/samples/sample_player.png`（サンプル画像）。
試すときは前者の内容を `game/src/lib.rs` に写して使う。
