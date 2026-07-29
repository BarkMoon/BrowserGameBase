//! ゲームロジックのスターター。
//!
//! このファイルを書き換えてゲームを作る。使える API の一覧は
//! [docs/api-call-style.md](../../docs/api-call-style.md) を参照。
//!
//! すぐ動く例が欲しいときは `samples/player-demo/` を参照
//! （矢印キーでプレイヤー画像を動かす最小例）。`samples/` は
//! 開発を始めるときにフォルダごと削除して構わない。

use engine::Game;
use wasm_bindgen::prelude::*;

/// スターターのゲーム。まずは案内テキストを描画するだけ。
struct MyGame;

impl Game for MyGame {
    fn update(&mut self) {
        // ここにゲームの状態更新（入力・ロジック）を書く。
    }

    fn draw(&self) {
        // ここに描画を書く。engine::draw_image / draw_text / draw_ascii などが使える。
        engine::draw_text("BrowserGameBase", 10, 10);
        engine::draw_text("game/src/lib.rs を編集して開発を始めましょう", 10, 34);
    }
}

/// wasm 読み込み時に自動実行される起動関数。
#[wasm_bindgen(start)]
pub fn start() {
    engine::run(MyGame);
}
