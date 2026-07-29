# 開発サーバの起動と外部アクセス

ゲームを実際にブラウザで動かして確認するための手順をまとめます。

## 全体の流れ

```
1. wasm をビルド（Rust → pkg/）
2. 開発サーバ(Vite)を起動
3. ブラウザで開いて確認（端末 / Tailscale 経由）
```

Rust 側のコード（`engine/` `game/`）を変更したときは **1 から**、
web 側（`web/`）だけの変更なら Vite の HMR が効くので **2 のみ**でよい。

## 1. wasm のビルド

リポジトリ直下で実行する。出力はルートの `pkg/` に生成される。

```powershell
wasm-pack build game --target web --out-dir ../pkg
```

> `wasm-pack` が PATH にない場合は `~/.cargo/bin/wasm-pack` を直接指定する。

## 2. 開発サーバの起動

### 注意：セッションをまたいで生かすには「独立プロセス」で起動する

Claude Code などのツールから**バックグラウンドタスクとして起動したサーバは、
そのセッションが終了すると一緒に停止する**（過去にこれで「接続できない」事象が発生した）。
確認作業の間ずっと生かしておきたい場合は、以下のように
**セッションから切り離した独立プロセス**として起動する。

```powershell
# PATH を最新化（Node.js を新規インストールした直後のシェル対策）
$env:Path = [System.Environment]::GetEnvironmentVariable("Path","Machine") + ";" +
            [System.Environment]::GetEnvironmentVariable("Path","User")

# vite をデタッチ起動（ウィンドウ非表示・親プロセスから独立）
Start-Process -FilePath "C:\Program Files\nodejs\node.exe" `
  -ArgumentList "D:\seisaku\BrowserGameBase\web\node_modules\vite\bin\vite.js" `
  -WorkingDirectory "D:\seisaku\BrowserGameBase\web" `
  -WindowStyle Hidden
```

手軽に前面で起動したいだけなら、通常どおり以下でもよい
（ただしそのシェル／セッションを閉じると止まる）。

```powershell
cd web
npm run dev
```

### 起動確認

```powershell
# 待ち受けを確認
Get-NetTCPConnection -LocalPort 5173 -State Listen

# HTTP 応答を確認
Invoke-WebRequest -UseBasicParsing "http://localhost:5173/"
```

## 3. ブラウザで確認

| アクセス元 | URL |
|---|---|
| 同じ端末 | http://localhost:5173/ （不可なら http://127.0.0.1:5173/） |
| スマホ等（Tailscale） | http://<TailscaleのIP>:5173/ （例: http://100.99.133.53:5173/） |

外部アクセスは `web/vite.config.js` の `server.host: true` により LAN／Tailscale の
全 IP で待ち受けている。Tailscale IP は `100.x.x.x` 帯（起動ログの `Network:` 行に表示）。

## サーバの停止

```powershell
Get-NetTCPConnection -LocalPort 5173 -State Listen |
  Select-Object -ExpandProperty OwningProcess -Unique |
  ForEach-Object { Stop-Process -Id $_ -Force }
```

## トラブルシューティング

| 症状 | 原因・対処 |
|---|---|
| `localhost:5173` に接続できない | サーバが停止している。手順 2 で再起動（独立プロセス推奨） |
| `node` が見つからない | シェルに PATH 未反映。手順 2 の PATH 最新化を実行、または新しいターミナルを開く |
| 画像が出ず `?キー名` の枠が出る | 画像未検出時のプレースホルダ。`web/public/assets/images/<キー>.png` の有無を確認 |
| Tailscale 経由で開けない | Tailscale が両端末で稼働しているか、IP が `100.x` 帯かを確認 |
