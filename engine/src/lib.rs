//! BrowserGameBase 基盤クレート（engine）
//!
//! ユーザーは [`Game`] トレイトを実装し、[`run`] でランタイムに登録する。
//! ランタイム（web 側）は毎フレーム [`engine_tick`] を呼び、
//! その中で `update()` → `draw()` が実行される。
//!
//! 描画・音声・入力の実体はブラウザ側にあり、web ランタイムが
//! `globalThis.host` として提供する関数を wasm-bindgen 経由で呼び出す。

use std::cell::RefCell;
use wasm_bindgen::prelude::*;

/// ユーザーが実装するゲーム本体。
///
/// ランタイムが毎フレーム `update()`（状態更新）→ `draw()`（描画）の順に呼ぶ。
pub trait Game {
    /// フレームごとの状態更新（入力の取得・ゲームロジック）。
    fn update(&mut self);
    /// フレームごとの描画。
    fn draw(&self);
}

/// キーの識別子（最小セット。順次拡張予定）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Key {
    Left,
    Right,
    Up,
    Down,
    Space,
}

impl Key {
    /// ブラウザの `KeyboardEvent.keyCode` 相当の値に変換する。
    fn code(self) -> u32 {
        match self {
            Key::Left => 37,
            Key::Up => 38,
            Key::Right => 39,
            Key::Down => 40,
            Key::Space => 32,
        }
    }
}

// web ランタイムが `globalThis.host` として提供する関数群。
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = host, js_name = drawImage)]
    fn host_draw_image(key: &str, x: i32, y: i32);
    #[wasm_bindgen(js_namespace = host, js_name = drawText)]
    fn host_draw_text(text: &str, x: i32, y: i32);
    #[wasm_bindgen(js_namespace = host, js_name = drawAscii)]
    fn host_draw_ascii(key: &str, x: i32, y: i32);
    #[wasm_bindgen(js_namespace = host, js_name = playSound)]
    fn host_play_sound(key: &str);
    #[wasm_bindgen(js_namespace = host, js_name = keyPressed)]
    fn host_key_pressed(code: u32) -> bool;
}

/// 論理キーで画像を描画する（`images/<key>.*`）。
pub fn draw_image(key: &str, x: i32, y: i32) {
    host_draw_image(key, x, y);
}

/// 文字列を描画する。
pub fn draw_text(text: &str, x: i32, y: i32) {
    host_draw_text(text, x, y);
}

/// 論理キーで ASCIIアート素材を描画する（`ascii/<key>.txt`）。
pub fn draw_ascii(key: &str, x: i32, y: i32) {
    host_draw_ascii(key, x, y);
}

/// 論理キーで音声を再生する（`audio/<key>.*`）。
pub fn play_sound(key: &str) {
    host_play_sound(key);
}

/// 指定キーが押されているかを返す。
pub fn key_pressed(key: Key) -> bool {
    host_key_pressed(key.code())
}

thread_local! {
    /// 現在実行中のゲーム。`run` で登録され、`engine_tick` から駆動される。
    static GAME: RefCell<Option<Box<dyn Game>>> = const { RefCell::new(None) };
}

/// ゲームをランタイムに登録して起動する。
///
/// ユーザーの `game` クレートの起動関数から呼び出す。
pub fn run(game: impl Game + 'static) {
    GAME.with(|g| *g.borrow_mut() = Some(Box::new(game)));
}

/// web ランタイムが毎フレーム呼び出すエントリポイント。
///
/// 登録済みのゲームに対して `update()` → `draw()` を実行する。
#[wasm_bindgen]
pub fn engine_tick() {
    GAME.with(|g| {
        if let Some(game) = g.borrow_mut().as_mut() {
            game.update();
            game.draw();
        }
    });
}
