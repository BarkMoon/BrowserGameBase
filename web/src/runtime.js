// web ランタイム：wasm(engine) とブラウザ API の橋渡し。
//
// `globalThis.host` に描画・音声・入力の実装を用意し、
// wasm 側（engine）から呼び出される。engine_tick を毎フレーム駆動する。

import init, { engine_tick } from '../../pkg/game.js';

/**
 * ランタイムを起動する。
 * @param {HTMLCanvasElement} canvas 描画先キャンバス
 */
export async function startRuntime(canvas) {
  const ctx = canvas.getContext('2d');

  // --- 入力：押下中のキーコード集合を保持 ---
  const pressed = new Set();
  window.addEventListener('keydown', (e) => pressed.add(e.keyCode));
  window.addEventListener('keyup', (e) => pressed.delete(e.keyCode));

  // --- 素材キャッシュ（論理キー → 実体） ---
  const imageCache = new Map();
  const asciiCache = new Map();

  globalThis.host = {
    // images/<key>.png を描画。未ロード時はプレースホルダを描いて存在を可視化する。
    drawImage(key, x, y) {
      let img = imageCache.get(key);
      if (!img) {
        img = new Image();
        img.src = `/assets/images/${key}.png`;
        imageCache.set(key, img);
      }
      if (img.complete && img.naturalWidth > 0) {
        ctx.drawImage(img, x, y);
      } else {
        ctx.strokeStyle = '#f0f';
        ctx.strokeRect(x, y, 32, 32);
        ctx.fillStyle = '#f0f';
        ctx.font = '10px monospace';
        ctx.fillText(`?${key}`, x, y - 2);
      }
    },

    // 文字列を描画。
    drawText(text, x, y) {
      ctx.fillStyle = '#eee';
      ctx.font = '16px monospace';
      ctx.textBaseline = 'top';
      ctx.fillText(text, x, y);
    },

    // ascii/<key>.txt を等幅で描画。非同期取得し、取得できるまでは何も描かない。
    drawAscii(key, x, y) {
      let lines = asciiCache.get(key);
      if (lines === undefined) {
        asciiCache.set(key, null); // ロード中マーク（多重取得防止）
        fetch(`/assets/ascii/${key}.txt`)
          .then((r) => (r.ok ? r.text() : Promise.reject(r.status)))
          .then((t) => asciiCache.set(key, t.split('\n')))
          .catch(() => asciiCache.set(key, [`?ascii:${key}`]));
        return;
      }
      if (!lines) return;
      ctx.fillStyle = '#0f0';
      ctx.font = '12px monospace';
      ctx.textBaseline = 'top';
      const lineHeight = 12;
      lines.forEach((line, i) => ctx.fillText(line, x, y + i * lineHeight));
    },

    // audio/<key>.mp3 を再生。
    playSound(key) {
      const audio = new Audio(`/assets/audio/${key}.mp3`);
      audio.play().catch(() => {});
    },

    // 指定キーコードが押下中かを返す。
    keyPressed(code) {
      return pressed.has(code);
    },
  };

  // wasm 初期化（game の start が実行され、ゲームが登録される）
  await init();

  // メインループ：毎フレーム、画面をクリアしてから engine_tick を駆動
  function loop() {
    ctx.clearRect(0, 0, canvas.width, canvas.height);
    engine_tick();
    requestAnimationFrame(loop);
  }
  requestAnimationFrame(loop);
}
