# Rust Memory Container Cheat-sheet (`Rust 1.100.1`)

[**🌐 Web アプリ ＆ カスタム画像 / PPTX 書き出し (GitHub Pages)**](https://usagi.github.io/rust-memory-container-cs/) · [**English README (README.md)**](README.md)

<picture>
  <source media="(prefers-color-scheme: light)" srcset="rust-memory-container-cs-ja-light.svg">
  <source media="(prefers-color-scheme: dark)" srcset="rust-memory-container-cs-ja-dark.svg">
  <img alt="Rust メモリーコンテナー早見表 (Rust 1.100.1)" src="rust-memory-container-cs-ja-dark.svg" width="100%">
</picture>

---

## 🌐 GitHub Pages Web アプリ

**[https://usagi.github.io/rust-memory-container-cs/](https://usagi.github.io/rust-memory-container-cs/)** から、ブラウザー上で言語・テーマ・解像度を選んで壁紙やスライド資料をその場で保存できます（Rust → WebAssembly ＋ ブラウザー Canvas による完全クライアントサイド生成、サーバー通信なし）。

- **9 言語対応**: 日本語 (`ja`)・English (`en`)・简体中文 (`zh-CN`)・繁體中文 (`zh-TW`)・한국어 (`ko`)・Deutsch (`de`)・Français (`fr`)・Español (`es`)・Português (`pt-BR`)。
- **4 つのカラーテーマ（＋ OS 連動 `System`）**:
  - **金環蝕 (Dark)** (`#0b1020`) ＆ **白夜 (Light)** (`#fff5e4`) — `UNArtDesign 1.1` パレット
  - **The First (Dark)** (`#0d0d0d`) ＆ **The First (Light)** (`#f2f2f2`) — 2020年オリジナル版互換パレット
  - 全テーマ・全意味色で WCAG コントラスト比 4.5:1 以上を検証済み。
- **5 つの保存形式 ＆ 任意解像度**:
  - **`SVG`** — `viewBox`・出力寸法・色・文字・矢頭を自己完結させたベクター SVG。
  - **`PNG` / `WebP` / `JPG`** — HD (`1280×720`) / FHD (`1920×1080`) / WQHD (`2560×1440`) / **4K (`3840×2160`)** / カスタム解像度に対応（16:9 以外の比率でも図を引き伸ばさず背景余白で比率を保持）。
  - **`PPTX`** — Rust のベクターシーングラフから直接生成される 16:9 PowerPoint スライド（図形・矢印・色分けされた型名テキストを PowerPoint / LibreOffice Impress / Google スライドでそのまま編集可能）。
- **順引き・逆引き経路ハイライト ＆ コンテナー詳細シート**: 中間の判断箱や `<...>` 枝、右端の型をホバー／ピン留めすると前後の到達経路と対応脚注が連動して浮かび上がり、型を選択するとメモリー配置・サンプルコード（ワンクリックコピー対応）・公式 `std` ドキュメントへの直リンクを確認できます。
- **デスク・壁貼り用の横1枚印刷対応 (`Ctrl+P`)**: `@media print` 専用紙面レイアウトにより、Web UI を除いた図面のみを純白地×高濃度インク（＋モノクロレーザー向けの網点ゼロ純黒 `白黒` モード切替対応）で横向き1枚に美しく印刷できます。

---

## 📄 リポジトリ同梱の SVG

Git LFS のバイナリ肥大化を避け高速にクローンできるよう、リポジトリ直下には `cargo run -p rmccs-cli` で決定論的に生成された軽量テキスト SVG を配置しています：

| 言語 | 金環蝕 (Dark) | 白夜 (Light) |
| :--- | :--- | :--- |
| **日本語 (`ja`)** | [`rust-memory-container-cs-ja-dark.svg`](rust-memory-container-cs-ja-dark.svg) | [`rust-memory-container-cs-ja-light.svg`](rust-memory-container-cs-ja-light.svg) |
| **English (`en`)** | [`rust-memory-container-cs-dark.svg`](rust-memory-container-cs-dark.svg) | [`rust-memory-container-cs-light.svg`](rust-memory-container-cs-light.svg) |

> **SVG の文字編集性とフォント字幅について**: SVG は検索・選択・再編集が可能な `<text>` 要素を保持しており、外部フォントや外部 CSS・スクリプトに依存しません。閲覧環境のシステムフォントによって字幅にわずかな差が生じるため、環境差のない固定ピクセル画像が必要な場合は Web アプリから **`PNG`** または **`WebP`** で書き出してご利用ください。

---

## 🛠️ ビルド・検証手順

```sh
# 1. ルート SVG 4種および Web 用静的アセット (`site/assets/`) の生成:
cargo run -p rmccs-cli

# 2. 遅延ロード用 WebAssembly モジュール (`site/pkg/`) のビルド:
wasm-pack build --target web --release --no-pack crates/rmccs-wasm --out-dir ../../site/pkg

# 3. テスト実行 (WCAG コントラスト比・9言語トークン整合性・矩形非重複・PPTX 検証):
cargo test --workspace
```

---

## ⚖️ ライセンス

- [MIT](LICENSE) © [USAGI.NETWORK](https://github.com/usagi/)（UI テーマトークンに [`site/UNUIT-LICENSE`](site/UNUIT-LICENSE) MIT を含む）。
