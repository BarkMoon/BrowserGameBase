# 開発環境セットアップ手順

BrowserGameBase を開発するために必要なツールの導入手順をまとめます。
対象プラットフォーム: **Windows**（PowerShell / winget 利用）

---

## 必要なコンポーネント一覧

| コンポーネント | 用途 | 導入方法 |
|---|---|---|
| Rust (rustc / cargo) | wasm コアのビルド | rustup |
| wasm32-unknown-unknown ターゲット | WebAssembly 向けコンパイル | rustup target add |
| wasm-pack | Rust → wasm パッケージ生成 | cargo install |
| Node.js (LTS) | Svelte / Vite フロントエンド | winget |

---

## 導入手順

### 1. Rust の更新（既にインストール済みの場合）

古い Rust では周辺ツールが動作しないことがあるため、最新版へ更新します。

```powershell
rustup update
```

> 実績: `1.62.1 (2022)` → `1.97.1 (2026-07)` に更新。

Rust 自体が未インストールの場合は https://rustup.rs から `rustup-init.exe` を導入してください。

### 2. WebAssembly ターゲットの追加

```powershell
rustup target add wasm32-unknown-unknown
```

確認:

```powershell
rustup target list --installed
# -> wasm32-unknown-unknown が表示されればOK
```

### 3. Node.js (LTS) の導入

```powershell
winget install --id OpenJS.NodeJS.LTS -e --accept-source-agreements --accept-package-agreements
```

> 実績: Node.js `24.18.0` を導入。
> インストール時に管理者昇格（UAC）ダイアログが表示されたら許可する。
> 導入後、PATH を反映させるため **新しいターミナルを開き直す**こと。

確認:

```powershell
node --version
npm --version
```

### 4. wasm-pack の導入

winget には未登録のため、cargo からソースビルドで導入します（数分かかる）。

```powershell
cargo install wasm-pack
```

確認:

```powershell
wasm-pack --version
```

> ⚠️ 注意: ビルドが途中で中断された場合はバイナリが生成されない。
> その場合は上記コマンドを再実行する。

---

## セットアップ状況チェックリスト

- [x] Rust 更新（1.97.1）
- [x] wasm32-unknown-unknown ターゲット追加
- [x] Node.js (LTS 24.18.0) 導入
- [x] wasm-pack 導入（0.15.0）

---

## 一括確認コマンド

導入状況をまとめて確認するには以下を実行します。

```powershell
rustc --version
cargo --version
rustup target list --installed
node --version
npm --version
wasm-pack --version
```
