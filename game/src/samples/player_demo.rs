//! サンプル：矢印キーでプレイヤー画像を動かす最小例（参考用）。
//!
//! これはサンプルです。`game/src/lib.rs` からは参照されておらず、
//! ビルドには含まれません。試すときは、このファイルの `MyGame` と `start`
//! の内容を `game/src/lib.rs` に写して使ってください。
//! 不要なら `game/src/samples/` をフォルダごと削除して構いません。
//!
//! 使用するサンプル画像は `web/public/assets/images/samples/sample_player.png`。
//! 論理キーはフォルダを含めた `"samples/sample_player"` になります。

use engine::{Game, Key};
use wasm_bindgen::prelude::*;

/// 矢印キーで動く最小のプレイヤー。
struct MyGame {
    x: i32,
    y: i32,
}

impl Game for MyGame {
    fn update(&mut self) {
        if engine::key_pressed(Key::Right) {
            self.x += 2;
        }
        if engine::key_pressed(Key::Left) {
            self.x -= 2;
        }
        if engine::key_pressed(Key::Up) {
            self.y -= 2;
        }
        if engine::key_pressed(Key::Down) {
            self.y += 2;
        }
    }

    fn draw(&self) {
        engine::draw_text("BrowserGameBase", 10, 10);
        engine::draw_image("samples/sample_player", self.x, self.y);
    }
}

#[wasm_bindgen(start)]
pub fn start() {
    engine::run(MyGame { x: 100, y: 100 });
}
