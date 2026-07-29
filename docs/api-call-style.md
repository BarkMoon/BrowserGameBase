# 機能の呼び出しスタイル

ユーザーはゲームロジックを Rust で記述し、`engine` クレートの関数を呼ぶことで
入力取得・画像描画・音声出力・ASCIIアート表示などの機能を利用します。

## 基本構造：Game トレイト

ユーザーは `game/src/lib.rs` で `Game` トレイトを実装します。
ランタイムが毎フレーム `update()` → `draw()` を呼び出します。

```rust
// game/src/lib.rs — ユーザーが書くコード
use engine::{Game, Key};

struct MyGame {
    x: i32,
}

impl Game for MyGame {
    // フレームごとの状態更新（入力・ロジック）
    fn update(&mut self) {
        if engine::key_pressed(Key::Right) {
            self.x += 2;
        }
        if engine::key_pressed(Key::Space) {
            engine::play_sound("jump");        // audio/jump.mp3 を再生
        }
    }

    // フレームごとの描画
    fn draw(&self) {
        engine::draw_image("player", self.x, 50); // images/player.png
        engine::draw_ascii("logo", 0, 0);         // ascii/logo.txt
    }
}
```

## 呼び出しの流れ

```
[ユーザーの game (Rust) ]
        │  engine::draw_image("player", x, y)
        ▼
[ engine クレート (Rust/wasm) ]
        │  wasm-bindgen 経由で JS 関数を呼ぶ
        ▼
[ web ランタイム (Svelte/JS) ]
        │  canvas / WebAudio / KeyboardEvent を操作
        ▼
[ ブラウザ ]
```

ユーザーは JS や canvas を直接触らず、**Rust の関数呼び出しだけ**でゲームを構築できます。

## 想定する主なAPI（予定）

| カテゴリ | 例 | 説明 |
|---|---|---|
| 入力 | `engine::key_pressed(Key::Space)` | キー押下状態の取得 |
| 画像 | `engine::draw_image("player", x, y)` | 論理キーで画像を描画 |
| 音声 | `engine::play_sound("jump")` | 論理キーで音声を再生 |
| ASCII | `engine::draw_ascii("logo", x, y)` | ASCIIアート素材を描画 |
| 文字 | `engine::draw_text("SCORE: 100", x, y)` | 文字列を描画 |

> ※ 上記は設計時点の想定であり、実装時に調整される可能性があります。

素材キーの解決方式は [logical-keys.md](./logical-keys.md)、
配置ルールは [asset-placement.md](./asset-placement.md) を参照してください。
