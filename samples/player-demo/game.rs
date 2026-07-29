//! player-demo サンプルのゲームロジック（参考用）。
//!
//! 試すには、このファイルの中身を `game/src/lib.rs` にコピーし、
//! `assets/images/player.png` を `web/public/assets/images/player.png` に置く。
//! （これはサンプルです。`samples/` はフォルダごと削除して構いません。）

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
        engine::draw_image("player", self.x, self.y);
    }
}

#[wasm_bindgen(start)]
pub fn start() {
    engine::run(MyGame { x: 100, y: 100 });
}
