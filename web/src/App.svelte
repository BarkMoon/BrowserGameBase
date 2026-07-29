<script>
  import { onMount } from 'svelte';
  import { startRuntime } from './runtime.js';

  let canvas;

  onMount(() => {
    startRuntime(canvas);
  });
</script>

<main>
  <h1>BrowserGameBase</h1>
  <p>矢印キーでプレイヤーを操作できます（サンプル）。</p>
  <canvas bind:this={canvas} width="640" height="480"></canvas>
</main>

<style>
  main {
    font-family: system-ui, sans-serif;
    color: #ddd;
    text-align: center;
  }
  canvas {
    border: 1px solid #444;
    background: #111;
    image-rendering: pixelated;
  }
</style>
