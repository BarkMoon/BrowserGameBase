//! ユーザーが記述するゲームロジックのサンプル。
//!
//! `engine::Game` を実装し、起動関数で `engine::run` に登録する。
//! ここを書き換えることでゲームを作る。

use engine::{Game, Key};
use wasm_bindgen::prelude::*;

/// サンプルゲーム：左右キーで矩形（プレイヤー）を動かすだけの最小例。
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

/// wasm 読み込み時に自動実行される起動関数。
#[wasm_bindgen(start)]
pub fn start() {
    engine::run(MyGame { x: 100, y: 100 });
}
