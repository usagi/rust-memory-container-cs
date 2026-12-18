# Rust Memory Container Cheat-sheet (`Rust 1.100.1`)

[**🌐 Interactive Web Studio & Custom-Size Exporter (GitHub Pages)**](https://usagi.github.io/rust-memory-container-cs/) · [**日本語 README (README.ja.md)**](README.ja.md)

<picture>
  <source media="(prefers-color-scheme: light)" srcset="rust-memory-container-cs-light.svg">
  <source media="(prefers-color-scheme: dark)" srcset="rust-memory-container-cs-dark.svg">
  <img alt="Rust Memory Container Cheat-sheet (Rust 1.100.1)" src="rust-memory-container-cs-dark.svg" width="100%">
</picture>

---

## 🌐 Interactive Web App & Custom Exporter

Open **[https://usagi.github.io/rust-memory-container-cs/](https://usagi.github.io/rust-memory-container-cs/)** to view, inspect, and export custom-sized wallpapers and presentation slides directly in your browser (100% client-side Rust → WebAssembly + Browser Canvas, zero server uploads):

- **9 Languages**: English (`en`), 日本語 (`ja`), 简体中文 (`zh-CN`), 繁體中文 (`zh-TW`), 한국어 (`ko`), Deutsch (`de`), Français (`fr`), Español (`es`), Português (`pt-BR`).
- **4 High-Contrast Color Themes (+ OS `System`)**:
  - **Annular Eclipse / 金環蝕 (Dark)** (`#0b1020`) & **Midnight Sun / 白夜 (Light)** (`#fff5e4`) — `UNArtDesign 1.1` palettes.
  - **The First (Dark)** (`#0d0d0d`) & **The First (Light)** (`#f2f2f2`) — Heritage 2020 original palettes.
  - All semantic paths and text roles verified at WCAG AA/AAA contrast (≥ 4.5:1).
- **5 Export Formats at Any Resolution**:
  - **`SVG`** — Self-contained vector file with explicit `viewBox`, dimensions, inline colors, and editable `<text>`.
  - **`PNG` / `WebP` / `JPG`** — Crisp raster exports at `1280×720` (HD), `1920×1080` (FHD), `2560×1440` (WQHD), `3840×2160` (4K), or any custom `W × H` (non-16:9 aspect ratios preserve geometry via theme-colored letterboxing without stretching).
  - **`PPTX`** — Native 16:9 Widescreen PowerPoint slide generated directly from the Rust vector scene graph (`DrawingML` editable shapes, arrows, and syntax-highlighted text boxes).
- **Interactive Decision-Tree Highlighting & Container Inspector**: Hover or pin any intermediate decision node, branch condition (`<...>`), or container row to trace upstream/downstream routes and linked footnotes; click or press `Enter` on any Rust type to inspect its memory placement, minimal code snippet (with one-click copy), and `doc.rust-lang.org/std` link.
- **Landscape Single-Sheet Printing (`Ctrl+P`)**: Dedicated `@media print` paper stylesheet renders a clean, full-chart landscape sheet on `#ffffff` white paper with high-density print colors (plus a pure `K=100%` `#000000` B&W mode for monochrome laser printers).

---

## 📄 Standalone SVG Sources in This Repository

To keep `git clone` fast and completely free of Git LFS binary bloat, this repository stores lightweight, self-contained plain-text SVGs generated deterministically by `cargo run -p rmccs-cli`:

| Language | Annular Eclipse (Dark) | Midnight Sun (Light) |
| :--- | :--- | :--- |
| **English (`en`)** | [`rust-memory-container-cs-dark.svg`](rust-memory-container-cs-dark.svg) | [`rust-memory-container-cs-light.svg`](rust-memory-container-cs-light.svg) |
| **日本語 (`ja`)** | [`rust-memory-container-cs-ja-dark.svg`](rust-memory-container-cs-ja-dark.svg) | [`rust-memory-container-cs-ja-light.svg`](rust-memory-container-cs-ja-light.svg) |

> **Note on SVG Text Editability & Font Rendering**: Standalone SVGs preserve live, searchable, editable `<text>` elements using system monospace (`Cascadia Code`, `JetBrains Mono`, `SFMono-Regular`, `Consolas`, `Liberation Mono`) and sans-serif font stacks with generous box margins. Because exact glyph widths vary slightly across operating systems, export **`PNG`** or **`WebP`** from the Web Studio when you need pixel-identical raster wallpapers.

---

## 🧭 Accessible Decision-Path Reference (`Rust 1.100.1` `std`)

| Container | Category | Decision Path | Docs |
| :--- | :--- | :--- | :--- |
| `&T ≈ *const T` | Borrow · Copy | References & Clone-on-Write → `<immutable>` | [std](https://doc.rust-lang.org/std/primitive.reference.html) |
| `&mut T ≈ *mut T` | Exclusive Borrow | References & Clone-on-Write → `<mut>` | [std](https://doc.rust-lang.org/std/primitive.reference.html) |
| `Cow<'a, B>` | Borrow or Owned (CoW) | References & Clone-on-Write → `<borrow \| CoW>` | [std](https://doc.rust-lang.org/std/borrow/enum.Cow.html) |
| `T` / `let mut x: T` | Stack · Zero-cost | Threads → `<single>` → Ownership → `<unique>` → Allocate → `<stack>` → Interior-mut → `<not needed>` | [std](https://doc.rust-lang.org/std/keyword.mut.html) |
| `Cell<T>` | Inline · `!Sync` · Zero-overhead | Threads → `<single>` → Ownership → `<unique>` → Allocate → `<stack>` → Interior-mut → `<needed>` → `<Copy \| move>` | [std](https://doc.rust-lang.org/std/cell/struct.Cell.html) |
| `RefCell<T>` | Inline · `!Sync` · Runtime borrow | Threads → `<single>` → Ownership → `<unique>` → Allocate → `<stack>` → Interior-mut → `<needed>` → `<& / &mut>` | [std](https://doc.rust-lang.org/std/cell/struct.RefCell.html) |
| `OnceCell<T>` / `LazyCell<T>` | Inline · `!Sync` · One-time init | Threads → `<single>` → Ownership → `<unique>` → Allocate → `<stack>` → Interior-mut → `<needed>` → `<once \| lazy>` | [std](https://doc.rust-lang.org/std/cell/struct.OnceCell.html) |
| `Box<T>` | Heap · Unique owner | Threads → `<single>` → Ownership → `<unique>` → Allocate → `<heap>` | [std](https://doc.rust-lang.org/std/boxed/struct.Box.html) |
| `Rc<T>` `(+ rc::Weak<T>)` | Heap · `!Send` · `!Sync` | Threads → `<single>` → Ownership → `<shared>` → Mutable → `<immutable>` | [std](https://doc.rust-lang.org/std/rc/struct.Rc.html) |
| `Rc<Cell<T>>` | Heap · Shared `!Sync` · Copy/move | Threads → `<single>` → Ownership → `<shared>` → Mutable → `<mut>` → `<Copy \| move>` | [std](https://doc.rust-lang.org/std/cell/struct.Cell.html) |
| `Rc<RefCell<T>>` | Heap · Shared `!Sync` · Dynamic `&mut` | Threads → `<single>` → Ownership → `<shared>` → Mutable → `<mut>` → `<& / &mut>` | [std](https://doc.rust-lang.org/std/cell/struct.RefCell.html) |
| `Rc<OnceCell<T>>` | Heap · Shared `!Sync` · Deferred init | Threads → `<single>` → Ownership → `<shared>` → Mutable → `<mut>` → `<once>` | [std](https://doc.rust-lang.org/std/cell/struct.OnceCell.html) |
| `OnceLock<T>` / `LazyLock<T>` | Static / Scoped · `Sync` | Threads → `<multiple>` → Ownership → `<unique: static/scope>` → R/W → `<once \| lazy>` | [std](https://doc.rust-lang.org/std/sync/struct.LazyLock.html) |
| `Atomic*` | Static / Scoped · Lock-free `Sync` | Threads → `<multiple>` → Ownership → `<unique: static/scope>` → R/W → `<bool \| int \| ptr>` | [std](https://doc.rust-lang.org/std/sync/atomic/index.html) |
| `Mutex<T>` | Static / Scoped · Blocking Lock | Threads → `<multiple>` → Ownership → `<unique: static/scope>` → R/W → `<reader/writer>` | [std](https://doc.rust-lang.org/std/sync/struct.Mutex.html) |
| `RwLock<T>` | Static / Scoped · Readers-Writer | Threads → `<multiple>` → Ownership → `<unique: static/scope>` → R/W → `<readers/writer>` | [std](https://doc.rust-lang.org/std/sync/struct.RwLock.html) |
| `Arc<T>` `(+ sync::Weak<T>)` | Heap · `Send + Sync` | Threads → `<multiple>` → Ownership → `<shared>` → Mutable → `<immutable>` | [std](https://doc.rust-lang.org/std/sync/struct.Arc.html) |
| `Arc<Atomic*>` | Heap · Shared Lock-free Flag/Counter | Threads → `<multiple>` → Ownership → `<shared>` → Mutable → `<mut>` → R/W → `<bool \| int \| ptr>` | [std](https://doc.rust-lang.org/std/sync/atomic/struct.AtomicBool.html) |
| `Arc<Mutex<T>>` | Heap · Shared Exclusive Lock | Threads → `<multiple>` → Ownership → `<shared>` → Mutable → `<mut>` → R/W → `<reader/writer>` | [std](https://doc.rust-lang.org/std/sync/struct.Mutex.html) |
| `Arc<RwLock<T>>` | Heap · Shared Readers-Writer Lock | Threads → `<multiple>` → Ownership → `<shared>` → Mutable → `<mut>` → R/W → `<readers/writer>` | [std](https://doc.rust-lang.org/std/sync/struct.RwLock.html) |

### Ecosystem Crates Beyond `std`

The diagram intentionally focuses strictly on Rust's standard library (`core` / `alloc` / `std`). For specialized workloads, consider these well-established community crates:

- [`parking_lot`](https://docs.rs/parking_lot) — Compact, non-poisoning `Mutex` and `RwLock` implementations.
- [`atomic_refcell`](https://docs.rs/atomic_refcell) — Thread-safe runtime borrow checking (`AtomicRefCell<T>`) that panics on contention rather than blocking.
- [`dashmap`](https://docs.rs/dashmap) / [`papaya`](https://docs.rs/papaya) — Concurrent sharded/lock-free hash maps.
- [`arc-swap`](https://docs.rs/arc-swap) — Lock-free read-heavy `Arc` pointer swapping.

---

## 🛠️ Building From Source

```sh
# 1. Regenerate root SVGs and static web assets (`site/assets/`):
cargo run -p rmccs-cli

# 2. Build the lazy-loaded export WebAssembly bundle (`site/pkg/`):
wasm-pack build --target web --release --no-pack crates/rmccs-wasm --out-dir ../../site/pkg

# 3. Run unit tests (WCAG contrast, 9-language token integrity, geometry & PPTX):
cargo test --workspace
```

---

## ❤ Contributors & Acknowledgements

- [@StevenBlack](https://github.com/StevenBlack) ([#1](https://github.com/usagi/rust-memory-container-cs/issues/1)), [@theInkSquid](https://github.com/theInkSquid) ([#2](https://github.com/usagi/rust-memory-container-cs/issues/2)), [@bobek](https://github.com/bobek) ([#5](https://github.com/usagi/rust-memory-container-cs/issues/5)), [@juhdanad](https://github.com/juhdanad) ([#6](https://github.com/usagi/rust-memory-container-cs/issues/6)), [@lengyijun](https://github.com/lengyijun) ([#8](https://github.com/usagi/rust-memory-container-cs/issues/8)), [@Legend-of-iPhoenix](https://github.com/Legend-of-iPhoenix) ([#10](https://github.com/usagi/rust-memory-container-cs/issues/10)), [@SabrinaJewson](https://github.com/SabrinaJewson) & [@yugaego](https://github.com/yugaego) ([#11](https://github.com/usagi/rust-memory-container-cs/issues/11)), [@sdroege](https://github.com/sdroege) ([#12](https://github.com/usagi/rust-memory-container-cs/issues/12)), and the Rust community on Reddit.

## ⚖️ License

- [MIT](LICENSE) © [USAGI.NETWORK](https://github.com/usagi/) (UI theme tokens include [`site/UNUIT-LICENSE`](site/UNUIT-LICENSE), MIT).
