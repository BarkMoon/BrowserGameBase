# player-demo（サンプル）

矢印キーでプレイヤー画像を上下左右に動かす最小サンプルです。

## 構成

```
player-demo/
├─ game.rs                    # サンプルのゲームロジック（参考用のソース）
└─ assets/
    └─ images/
        └─ player.png         # サンプル画像（青地に白丸）
```

## 試し方

1. `game.rs` の中身を `game/src/lib.rs` にコピーする。
2. `assets/images/player.png` を `web/public/assets/images/player.png` にコピーする。
3. wasm をビルドして開発サーバを起動する（手順は [docs/dev-server.md](../../docs/dev-server.md)）。
4. ブラウザで開き、矢印キーでプレイヤーが動けば成功。

> このフォルダはサンプルです。不要になったら `samples/` ごと削除して構いません。
