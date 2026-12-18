//! Strongly typed 9-language localization tables (`en`, `ja`, `zh-CN`, `zh-TW`, `ko`, `de`, `fr`, `es`, `pt-BR`).
//!
//! Terminology rules:
//! - Rust language keywords, operators, traits, type names, and universal systems/concurrency notation
//!   (`<mut>`, `<Copy | move>`, `<& / &mut>`, `<once | lazy>`, `<once>`, `<bool | int | ptr>`,
//!   `<reader/writer>`, `<readers/writer>`, `<&ref | *deref>`, `R/W`, `Clone-on-Write`, `CoW`, `static/scope`)
//!   are **never** translated into unnatural calques.
//! - Natural-language decision labels and footnotes follow each language's idiomatic Rust community
//!   terminology (*The Rust Programming Language* community translations).

/// Supported natural languages ordered by global Rust community usage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Lang {
	/// English (`en`)
	En,
	/// Japanese (`ja` — 日本語)
	Ja,
	/// Simplified Chinese (`zh-CN` — 简体中文)
	ZhCn,
	/// Traditional Chinese (`zh-TW` — 繁體中文)
	ZhTw,
	/// Korean (`ko` — 한국어)
	Ko,
	/// German (`de` — Deutsch)
	De,
	/// French (`fr` — Français)
	Fr,
	/// Spanish (`es` — Español)
	Es,
	/// Brazilian Portuguese (`pt-BR` — Português)
	PtBr,
}

impl Lang {
	/// All 9 supported languages.
	pub const ALL: [Self; 9] = [
		Self::En,
		Self::Ja,
		Self::ZhCn,
		Self::ZhTw,
		Self::Ko,
		Self::De,
		Self::Fr,
		Self::Es,
		Self::PtBr,
	];

	/// BCP-47 language tag (`"en"`, `"ja"`, `"zh-CN"`, `"zh-TW"`, `"ko"`, `"de"`, `"fr"`, `"es"`, `"pt-BR"`).
	#[must_use]
	pub const fn code(self) -> &'static str {
		match self {
			Self::En => "en",
			Self::Ja => "ja",
			Self::ZhCn => "zh-CN",
			Self::ZhTw => "zh-TW",
			Self::Ko => "ko",
			Self::De => "de",
			Self::Fr => "fr",
			Self::Es => "es",
			Self::PtBr => "pt-BR",
		}
	}

	/// Endonym (native display name) for the unified language selector.
	#[must_use]
	pub const fn native_name(self) -> &'static str {
		match self {
			Self::En => "English",
			Self::Ja => "日本語",
			Self::ZhCn => "简体中文",
			Self::ZhTw => "繁體中文",
			Self::Ko => "한국어",
			Self::De => "Deutsch",
			Self::Fr => "Français",
			Self::Es => "Español",
			Self::PtBr => "Português (BR)",
		}
	}

	/// Parses a BCP-47 tag or prefix (case-insensitive, e.g. `"ja-JP"` -> `Ja`, `"zh-TW"` / `"zh-Hant"` -> `ZhTw`).
	#[must_use]
	pub fn parse(raw: &str) -> Option<Self> {
		let lower = raw.trim().to_ascii_lowercase();
		match lower.as_str() {
			"en" | "en-us" | "en-gb" => Some(Self::En),
			"ja" | "ja-jp" => Some(Self::Ja),
			"zh-cn" | "zh-hans" | "zh-sg" | "zh" => Some(Self::ZhCn),
			"zh-tw" | "zh-hant" | "zh-hk" | "zh-mo" => Some(Self::ZhTw),
			"ko" | "ko-kr" => Some(Self::Ko),
			"de" | "de-de" | "de-at" | "de-ch" => Some(Self::De),
			"fr" | "fr-fr" | "fr-ca" => Some(Self::Fr),
			"es" | "es-es" | "es-419" | "es-mx" => Some(Self::Es),
			"pt-br" | "pt" | "pt-pt" => Some(Self::PtBr),
			_ => {
				if lower.starts_with("ja") {
					Some(Self::Ja)
				} else if lower.starts_with("zh-tw") || lower.starts_with("zh-hk") || lower.starts_with("zh-hant") {
					Some(Self::ZhTw)
				} else if lower.starts_with("zh") {
					Some(Self::ZhCn)
				} else if lower.starts_with("ko") {
					Some(Self::Ko)
				} else if lower.starts_with("de") {
					Some(Self::De)
				} else if lower.starts_with("fr") {
					Some(Self::Fr)
				} else if lower.starts_with("es") {
					Some(Self::Es)
				} else if lower.starts_with("pt") {
					Some(Self::PtBr)
				} else if lower.starts_with("en") {
					Some(Self::En)
				} else {
					None
				}
			}
		}
	}

	/// Returns `true` for CJK scripts (`ja`, `zh-CN`, `zh-TW`, `ko`).
	#[must_use]
	pub const fn is_cjk(self) -> bool {
		matches!(self, Self::Ja | Self::ZhCn | Self::ZhTw | Self::Ko)
	}

	/// Returns the static [`Dict`] for this language.
	#[must_use]
	pub const fn dict(self) -> &'static Dict {
		match self {
			Self::En => &DICT_EN,
			Self::Ja => &DICT_JA,
			Self::ZhCn => &DICT_ZH_CN,
			Self::ZhTw => &DICT_ZH_TW,
			Self::Ko => &DICT_KO,
			Self::De => &DICT_DE,
			Self::Fr => &DICT_FR,
			Self::Es => &DICT_ES,
			Self::PtBr => &DICT_PT_BR,
		}
	}
}

/// Compile-time verified dictionary for natural-language diagram concepts, footnotes, and minimal Web UI controls.
#[derive(Debug, Clone, Copy)]
pub struct Dict {
	// --- Diagram Header & Accessibility ---
	pub subtitle: &'static str,
	pub svg_title: &'static str,
	pub svg_desc: &'static str,
	pub ref_box_caption: &'static str,

	// --- Decision Node Titles (`R/W` is invariant across all languages) ---
	pub node_threads: &'static str,
	pub node_ownership: &'static str,
	pub node_allocate: &'static str,
	pub node_interior_mut: &'static str,
	pub node_mutable: &'static str,
	pub node_type_init: &'static str,

	// --- Conceptual Branch Labels (Rust syntax/operators are invariant constants in `scene.rs`) ---
	pub br_single: &'static str,
	pub br_multiple: &'static str,
	pub br_unique: &'static str,
	pub br_unique_scoped: &'static str,
	pub br_shared: &'static str,
	pub br_stack: &'static str,
	pub br_heap: &'static str,
	pub br_not_needed: &'static str,
	pub br_needed: &'static str,
	pub br_immutable: &'static str,
	pub br_cow: &'static str,

	// --- 4 Concise 2-Line Footnotes (`†1`..`†4`) ---
	pub fn1: [&'static str; 2],
	pub fn2: [&'static str; 2],
	pub fn3: [&'static str; 2],
	pub fn4: [&'static str; 2],

	// --- Minimal Plan-A Web UI Controls ---
	pub ui_theme_label: &'static str,
	pub ui_theme_system: &'static str,
	pub ui_theme_annular: &'static str,
	pub ui_theme_midnight: &'static str,
	pub ui_lang_label: &'static str,
	pub ui_export_btn: &'static str,
	pub ui_format: &'static str,
	pub ui_resolution: &'static str,
	pub ui_custom_size: &'static str,
	pub ui_lock_ratio: &'static str,
	pub ui_download_action: &'static str,
	pub ui_busy_action: &'static str,
	pub ui_print_heading: &'static str,
	pub ui_print_mono: &'static str,
	pub ui_print_color: &'static str,
	pub ui_print_hint: &'static str,
	pub ui_print_action: &'static str,
	pub ui_reference_toggle: &'static str,
	pub ui_copy: &'static str,
	pub ui_copied: &'static str,
	pub ui_close: &'static str,
}

pub const DICT_EN: Dict = Dict {
	subtitle: "Ownership, Smart Pointers & Interior Mutability",
	svg_title: "Rust Memory Container Cheat-sheet (Rust 1.100.1)",
	svg_desc: "Decision flowchart from thread count, ownership, allocation, and mutability to Rust std smart pointers and synchronization containers.",
	ref_box_caption: "References & Clone-on-Write",
	node_threads: "Threads",
	node_ownership: "Ownership",
	node_allocate: "Allocate",
	node_interior_mut: "Interior-mut",
	node_mutable: "Mutable",
	node_type_init: "Type / Init",
	br_single: "<single>",
	br_multiple: "<multiple>",
	br_unique: "<unique>",
	br_unique_scoped: "<unique: static/scope>",
	br_shared: "<shared>",
	br_stack: "<stack>",
	br_heap: "<heap>",
	br_not_needed: "<not needed>",
	br_needed: "<needed>",
	br_immutable: "<immutable>",
	br_cow: "<borrow | CoW>",
	fn1: [
		"(†1) `mut` is a binding/borrow keyword (`let mut x: T`), not a container.",
		"Use `T` (stack) or `Box<T>` (heap) when compile-time borrows suffice.",
	],
	fn2: [
		"(†2) `Atomic*` covers `bool`, integers (`i8..u64`, `*size`) & `AtomicPtr<T>`.",
		"Lock-free 1-value ops with `Ordering`; use `Mutex<T>` for multi-field state.",
	],
	fn3: [
		"(†3) `Cell<T>` copies/moves (`Copy`, `.replace()`); `RefCell<T>` checks borrows.",
		"Pair `Rc<T>` / `Arc<T>` with `rc::Weak<T>` / `sync::Weak<T>` against cycles.",
	],
	fn4: [
		"(†4) Multi-thread `<unique>` lives in `static` or `thread::scope` without `Arc`.",
		"`OnceCell` / `OnceLock` set once; `LazyCell` / `LazyLock` init on 1st access.",
	],
	ui_theme_label: "Theme",
	ui_theme_system: "System",
	ui_theme_annular: "Annular Eclipse (Dark)",
	ui_theme_midnight: "Midnight Sun (Light)",
	ui_lang_label: "Language",
	ui_export_btn: "Export / Print",
	ui_format: "Format",
	ui_resolution: "Resolution",
	ui_custom_size: "Custom",
	ui_lock_ratio: "16:9",
	ui_download_action: "Download",
	ui_busy_action: "Generating…",
	ui_print_heading: "Print / PDF",
	ui_print_mono: "B&W",
	ui_print_color: "Color",
	ui_print_hint: "Landscape · Full chart",
	ui_print_action: "Print…",
	ui_reference_toggle: "Decision Table",
	ui_copy: "Copy",
	ui_copied: "Copied ✓",
	ui_close: "Close",
};

pub const DICT_JA: Dict = Dict {
	subtitle: "所有権・スマートポインター・内部可変性",
	svg_title: "Rust メモリーコンテナー早見表 (Rust 1.100.1)",
	svg_desc: "スレッド数・所有権・確保先・可変性から Rust 標準ライブラリーのスマートポインターや同期コンテナーを選ぶ決定木。",
	ref_box_caption: "参照と Clone-on-Write",
	node_threads: "スレッド",
	node_ownership: "所有権",
	node_allocate: "確保先",
	node_interior_mut: "内部可変性",
	node_mutable: "可変性",
	node_type_init: "型・初期化",
	br_single: "<単一>",
	br_multiple: "<複数>",
	br_unique: "<単独>",
	br_unique_scoped: "<単独: static/scope>",
	br_shared: "<共有>",
	br_stack: "<スタック>",
	br_heap: "<ヒープ>",
	br_not_needed: "<不要>",
	br_needed: "<必要>",
	br_immutable: "<不変>",
	br_cow: "<借用 | CoW>",
	fn1: [
		"(†1) `mut` はコンテナー型ではなく、束縛や借用の可変指定（`let mut x: T`）",
		"静的な借用検査で済むなら、スタックの `T` かヒープの `Box<T>` で十分",
	],
	fn2: [
		"(†2) `Atomic*` は `bool`・整数（`i8..i64`, `u8..u64`, `*size`）・`AtomicPtr<T>` の総称",
		"単一値を `Ordering` 指定でロックフリー操作。複数値の保護には `Mutex<T>`",
	],
	fn3: [
		"(†3) `Cell<T>` はコピー／移動（`Copy`, `.replace()`）、`RefCell<T>` は実行時借用検査",
		"`Rc<T>` / `Arc<T>` の循環参照対策には `rc::Weak<T>` / `sync::Weak<T>` を併用",
	],
	fn4: [
		"(†4) 複数スレッド＋単独所有は `static` 変数や `thread::scope` で `Arc` なしに利用",
		"`OnceCell` / `OnceLock` は1回設定、`LazyCell` / `LazyLock` は初回参照時に初期化",
	],
	ui_theme_label: "テーマ",
	ui_theme_system: "System",
	ui_theme_annular: "金環蝕 (Dark)",
	ui_theme_midnight: "白夜 (Light)",
	ui_lang_label: "言語",
	ui_export_btn: "保存・印刷",
	ui_format: "形式",
	ui_resolution: "解像度",
	ui_custom_size: "カスタム",
	ui_lock_ratio: "16:9",
	ui_download_action: "保存",
	ui_busy_action: "生成中…",
	ui_print_heading: "印刷 / PDF",
	ui_print_mono: "白黒",
	ui_print_color: "カラー",
	ui_print_hint: "横向き・図全体",
	ui_print_action: "印刷…",
	ui_reference_toggle: "経路一覧",
	ui_copy: "コピー",
	ui_copied: "コピー済 ✓",
	ui_close: "閉じる",
};

pub const DICT_ZH_CN: Dict = Dict {
	subtitle: "所有权、智能指针与内部可变性",
	svg_title: "Rust 内存容器速查表 (Rust 1.100.1)",
	svg_desc: "按线程数、所有权、内存分配与可变性选择 Rust 标准库智能指针和同步容器的决策图。",
	ref_box_caption: "引用与 Clone-on-Write",
	node_threads: "线程",
	node_ownership: "所有权",
	node_allocate: "分配",
	node_interior_mut: "内部可变性",
	node_mutable: "可变性",
	node_type_init: "类型 / 初始化",
	br_single: "<单线程>",
	br_multiple: "<多线程>",
	br_unique: "<独占>",
	br_unique_scoped: "<独占: static/scope>",
	br_shared: "<共享>",
	br_stack: "<栈>",
	br_heap: "<堆>",
	br_not_needed: "<不需要>",
	br_needed: "<需要>",
	br_immutable: "<不可变>",
	br_cow: "<借用 | CoW>",
	fn1: [
		"(†1) `mut` 是绑定/借用修饰符（`let mut x: T`），并非独立的容器类型",
		"编译期借用检查足够时，直接用栈上的 `T` 或堆上的 `Box<T>`",
	],
	fn2: [
		"(†2) `Atomic*` 涵盖 `bool`、整数（`i8..i64`, `u8..u64`, `*size`）与 `AtomicPtr<T>`",
		"配合 `Ordering` 提供单值无锁原子操作；多字段不变量请用 `Mutex<T>`",
	],
	fn3: [
		"(†3) `Cell<T>` 通过复制/移动更新（`Copy`, `.replace()`）；`RefCell<T>` 运行时检查借用",
		"`Rc<T>` / `Arc<T>` 存在循环引用风险时，配合 `rc::Weak<T>` / `sync::Weak<T>`",
	],
	fn4: [
		"(†4) 多线程独占用于 `static` 全局变量或 `thread::scope` 跨线程借用，无需 `Arc`",
		"`OnceCell` / `OnceLock` 单次写入；`LazyCell` / `LazyLock` 首次访问时自动初始化",
	],
	ui_theme_label: "主题",
	ui_theme_system: "System",
	ui_theme_annular: "金环食 (Dark)",
	ui_theme_midnight: "白夜 (Light)",
	ui_lang_label: "语言",
	ui_export_btn: "导出 / 打印",
	ui_format: "格式",
	ui_resolution: "分辨率",
	ui_custom_size: "自定义",
	ui_lock_ratio: "16:9",
	ui_download_action: "下载",
	ui_busy_action: "生成中…",
	ui_print_heading: "打印 / PDF",
	ui_print_mono: "黑白",
	ui_print_color: "彩色",
	ui_print_hint: "横向 · 完整图表",
	ui_print_action: "打印…",
	ui_reference_toggle: "路径表",
	ui_copy: "复制",
	ui_copied: "已复制 ✓",
	ui_close: "关闭",
};

pub const DICT_ZH_TW: Dict = Dict {
	subtitle: "所有權、智慧指標與內部可變性",
	svg_title: "Rust 記憶體容器速查表 (Rust 1.100.1)",
	svg_desc: "依執行緒數、所有權、配置與可變性選擇 Rust 標準函式庫智慧指標與同步容器的決策圖。",
	ref_box_caption: "參照與 Clone-on-Write",
	node_threads: "執行緒",
	node_ownership: "所有權",
	node_allocate: "配置",
	node_interior_mut: "內部可變性",
	node_mutable: "可變性",
	node_type_init: "型別 / 初始化",
	br_single: "<單執行緒>",
	br_multiple: "<多執行緒>",
	br_unique: "<獨佔>",
	br_unique_scoped: "<獨佔: static/scope>",
	br_shared: "<共享>",
	br_stack: "<stack>",
	br_heap: "<heap>",
	br_not_needed: "<不需要>",
	br_needed: "<需要>",
	br_immutable: "<不可變>",
	br_cow: "<借用 | CoW>",
	fn1: [
		"(†1) `mut` 是綁定/借用關鍵字（`let mut x: T`），並非獨立的容器型別",
		"編譯期借用規則足夠時，直接使用 stack 上的 `T` 或 heap 上的 `Box<T>`",
	],
	fn2: [
		"(†2) `Atomic*` 涵蓋 `bool`、整數（`i8..i64`, `u8..u64`, `*size`）與 `AtomicPtr<T>`",
		"搭配 `Ordering` 提供單值無鎖原子操作；多欄位不變量請用 `Mutex<T>`",
	],
	fn3: [
		"(†3) `Cell<T>` 以複製/移動更新（`Copy`, `.replace()`）；`RefCell<T>` 執行期檢查借用",
		"`Rc<T>` / `Arc<T>` 可能產生循環參照時，搭配 `rc::Weak<T>` / `sync::Weak<T>`",
	],
	fn4: [
		"(†4) 多執行緒獨佔用於 `static` 全域變數或 `thread::scope` 借用，無須 `Arc`",
		"`OnceCell` / `OnceLock` 單次寫入；`LazyCell` / `LazyLock` 首次存取時自動初始化",
	],
	ui_theme_label: "主題",
	ui_theme_system: "System",
	ui_theme_annular: "金環蝕 (Dark)",
	ui_theme_midnight: "白夜 (Light)",
	ui_lang_label: "語言",
	ui_export_btn: "匯出 / 列印",
	ui_format: "格式",
	ui_resolution: "解析度",
	ui_custom_size: "自訂",
	ui_lock_ratio: "16:9",
	ui_download_action: "下載",
	ui_busy_action: "產生中…",
	ui_print_heading: "列印 / PDF",
	ui_print_mono: "黑白",
	ui_print_color: "彩色",
	ui_print_hint: "橫向 · 完整圖表",
	ui_print_action: "列印…",
	ui_reference_toggle: "路徑表",
	ui_copy: "複製",
	ui_copied: "已複製 ✓",
	ui_close: "關閉",
};

pub const DICT_KO: Dict = Dict {
	subtitle: "소유권 · 스마트 포인터 · 내부 가변성",
	svg_title: "Rust 메모리 컨테이너 치트시트 (Rust 1.100.1)",
	svg_desc: "스레드 수, 소유권, 할당, 가변성에 따라 Rust 표준 라이브러리 스마트 포인터와 동기화 컨테이너를 고르는 결정 트리.",
	ref_box_caption: "참조와 Clone-on-Write",
	node_threads: "스레드",
	node_ownership: "소유권",
	node_allocate: "할당",
	node_interior_mut: "내부 가변성",
	node_mutable: "가변성",
	node_type_init: "타입 / 초기화",
	br_single: "<단일>",
	br_multiple: "<다중>",
	br_unique: "<단독>",
	br_unique_scoped: "<단독: static/scope>",
	br_shared: "<공유>",
	br_stack: "<스택>",
	br_heap: "<힙>",
	br_not_needed: "<불필요>",
	br_needed: "<필요>",
	br_immutable: "<불변>",
	br_cow: "<대여 | CoW>",
	fn1: [
		"(†1) `mut`는 별도 컨테이너 타입이 아닌 바인딩/대여 키워드(`let mut x: T`)",
		"컴파일 타임 대여 검사로 충분하면 스택의 `T` 또는 힙의 `Box<T>`로 충분",
	],
	fn2: [
		"(†2) `Atomic*`는 `bool`, 정수(`i8..i64`, `u8..u64`, `*size`), `AtomicPtr<T>` 포함",
		"`Ordering` 단일 값 락프리 연산용이며, 복합 상태 보호에는 `Mutex<T>` 사용",
	],
	fn3: [
		"(†3) `Cell<T>`은 복사/이동(`Copy`, `.replace()`), `RefCell<T>`은 런타임 대여 검사",
		"`Rc<T>` / `Arc<T>` 순환 참조 방지 시 `rc::Weak<T>` / `sync::Weak<T>` 병행",
	],
	fn4: [
		"(†4) 다중 스레드 단독 소유는 `static` 전역이나 `thread::scope`에서 `Arc` 없이 사용",
		"`OnceCell` / `OnceLock`은 1회 설정, `LazyCell` / `LazyLock`은 첫 접근 시 초기화",
	],
	ui_theme_label: "테마",
	ui_theme_system: "System",
	ui_theme_annular: "금환식 (Dark)",
	ui_theme_midnight: "백야 (Light)",
	ui_lang_label: "언어",
	ui_export_btn: "저장 · 인쇄",
	ui_format: "형식",
	ui_resolution: "해상도",
	ui_custom_size: "직접 입력",
	ui_lock_ratio: "16:9",
	ui_download_action: "다운로드",
	ui_busy_action: "생성 중…",
	ui_print_heading: "인쇄 / PDF",
	ui_print_mono: "흑백",
	ui_print_color: "컬러",
	ui_print_hint: "가로 방향 · 전체 도표",
	ui_print_action: "인쇄…",
	ui_reference_toggle: "경로 표",
	ui_copy: "복사",
	ui_copied: "복사됨 ✓",
	ui_close: "닫기",
};

pub const DICT_DE: Dict = Dict {
	subtitle: "Ownership, Smart Pointer & Interior Mutability",
	svg_title: "Rust Memory Container Cheat-sheet (Rust 1.100.1)",
	svg_desc: "Entscheidungsbaum für Smart Pointer und Synchronisations-Container der Rust-Standardbibliothek.",
	ref_box_caption: "Referenzen & Clone-on-Write",
	node_threads: "Threads",
	node_ownership: "Ownership",
	node_allocate: "Allokation",
	node_interior_mut: "Interior-mut",
	node_mutable: "Mutabilität",
	node_type_init: "Typ / Init",
	br_single: "<einzeln>",
	br_multiple: "<mehrere>",
	br_unique: "<exklusiv>",
	br_unique_scoped: "<exklusiv: static/scope>",
	br_shared: "<geteilt>",
	br_stack: "<stack>",
	br_heap: "<heap>",
	br_not_needed: "<nein>",
	br_needed: "<ja>",
	br_immutable: "<immutable>",
	br_cow: "<borrow | CoW>",
	fn1: [
		"(†1) `mut` ist ein Bindungs-/Borrow-Keyword (`let mut x: T`), kein Containertyp.",
		"Genügen Compile-Time-Borrows, reicht `T` (Stack) oder `Box<T>` (Heap).",
	],
	fn2: [
		"(†2) `Atomic*`: `bool`, Integer (`i8..u64`, `*size`) und `AtomicPtr<T>`.",
		"Lock-freie Einzelwert-Ops mit `Ordering`; für mehrere Felder `Mutex<T>`.",
	],
	fn3: [
		"(†3) `Cell<T>` kopiert/bewegt (`Copy`, `.replace()`); `RefCell<T>` prüft zur Laufzeit.",
		"Gegen Zyklen bei `Rc<T>` / `Arc<T>`: `rc::Weak<T>` / `sync::Weak<T>`.",
	],
	fn4: [
		"(†4) Exklusiv im Multi-Thread ohne `Arc` via `static` oder `thread::scope`.",
		"`OnceCell` / `OnceLock` setzen 1×; `LazyCell` / `LazyLock` beim Erstzugriff.",
	],
	ui_theme_label: "Theme",
	ui_theme_system: "System",
	ui_theme_annular: "Annular Eclipse (Dark)",
	ui_theme_midnight: "Midnight Sun (Light)",
	ui_lang_label: "Sprache",
	ui_export_btn: "Export / Druck",
	ui_format: "Format",
	ui_resolution: "Auflösung",
	ui_custom_size: "Custom",
	ui_lock_ratio: "16:9",
	ui_download_action: "Download",
	ui_busy_action: "Erzeuge…",
	ui_print_heading: "Drucken / PDF",
	ui_print_mono: "S/W",
	ui_print_color: "Farbe",
	ui_print_hint: "Querformat · Gesamtes Diagramm",
	ui_print_action: "Drucken…",
	ui_reference_toggle: "Pfadtabelle",
	ui_copy: "Kopieren",
	ui_copied: "Kopiert ✓",
	ui_close: "Schließen",
};

pub const DICT_FR: Dict = Dict {
	subtitle: "Ownership, pointeurs intelligents & mutabilité interne",
	svg_title: "Rust Memory Container Cheat-sheet (Rust 1.100.1)",
	svg_desc: "Arbre de décision des pointeurs intelligents et conteneurs synchronisés de la bibliothèque standard Rust.",
	ref_box_caption: "Références & Clone-on-Write",
	node_threads: "Threads",
	node_ownership: "Ownership",
	node_allocate: "Allocation",
	node_interior_mut: "Mut. interne",
	node_mutable: "Mutabilité",
	node_type_init: "Type / Init",
	br_single: "<unique>",
	br_multiple: "<multiples>",
	br_unique: "<exclusif>",
	br_unique_scoped: "<exclusif: static/scope>",
	br_shared: "<partagé>",
	br_stack: "<stack>",
	br_heap: "<heap>",
	br_not_needed: "<non>",
	br_needed: "<oui>",
	br_immutable: "<immuable>",
	br_cow: "<borrow | CoW>",
	fn1: [
		"(†1) `mut` est un mot-clé de liaison/emprunt (`let mut x: T`), pas un conteneur.",
		"Si la vérif. à la compilation suffit, utilisez `T` (stack) ou `Box<T>` (heap).",
	],
	fn2: [
		"(†2) `Atomic*` : `bool`, entiers (`i8..u64`, `*size`) et `AtomicPtr<T>`.",
		"Opérations lock-free à 1 valeur (`Ordering`) ; `Mutex<T>` pour plusieurs champs.",
	],
	fn3: [
		"(†3) `Cell<T>` copie/déplace (`Copy`, `.replace()`) ; `RefCell<T>` vérifie à l'exécution.",
		"Associez `Rc<T>` / `Arc<T>` à `rc::Weak<T>` / `sync::Weak<T>` (cycles).",
	],
	fn4: [
		"(†4) En multi-threads exclusif, utilisé dans `static` ou `thread::scope` sans `Arc`.",
		"`OnceCell` / `OnceLock` écrivent 1 fois ; `LazyCell` / `LazyLock` au 1er accès.",
	],
	ui_theme_label: "Thème",
	ui_theme_system: "System",
	ui_theme_annular: "Annular Eclipse (Dark)",
	ui_theme_midnight: "Midnight Sun (Light)",
	ui_lang_label: "Langue",
	ui_export_btn: "Export / Impr.",
	ui_format: "Format",
	ui_resolution: "Résolution",
	ui_custom_size: "Perso",
	ui_lock_ratio: "16:9",
	ui_download_action: "Télécharger",
	ui_busy_action: "Génération…",
	ui_print_heading: "Imprimer / PDF",
	ui_print_mono: "N&B",
	ui_print_color: "Couleur",
	ui_print_hint: "Paysage · Schéma complet",
	ui_print_action: "Imprimer…",
	ui_reference_toggle: "Tableau",
	ui_copy: "Copier",
	ui_copied: "Copié ✓",
	ui_close: "Fermer",
};

pub const DICT_ES: Dict = Dict {
	subtitle: "Ownership, punteros inteligentes y mutabilidad interior",
	svg_title: "Rust Memory Container Cheat-sheet (Rust 1.100.1)",
	svg_desc: "Diagrama de decisión de punteros inteligentes y contenedores de sincronización en la std de Rust.",
	ref_box_caption: "Referencias y Clone-on-Write",
	node_threads: "Hilos",
	node_ownership: "Ownership",
	node_allocate: "Asignación",
	node_interior_mut: "Mut. interior",
	node_mutable: "Mutabilidad",
	node_type_init: "Tipo / Init",
	br_single: "<único>",
	br_multiple: "<múltiples>",
	br_unique: "<exclusivo>",
	br_unique_scoped: "<exclusivo: static/scope>",
	br_shared: "<compartido>",
	br_stack: "<stack>",
	br_heap: "<heap>",
	br_not_needed: "<no>",
	br_needed: "<sí>",
	br_immutable: "<inmutable>",
	br_cow: "<borrow | CoW>",
	fn1: [
		"(†1) `mut` es palabra clave de enlace/préstamo (`let mut x: T`), no un contenedor.",
		"Si basta el chequeo en compilación, usa `T` en stack o `Box<T>` en heap.",
	],
	fn2: [
		"(†2) `Atomic*`: `bool`, enteros (`i8..u64`, `*size`) y `AtomicPtr<T>`.",
		"Ops lock-free de 1 valor con `Ordering`; usa `Mutex<T>` para varios campos.",
	],
	fn3: [
		"(†3) `Cell<T>` copia/mueve (`Copy`, `.replace()`); `RefCell<T>` valida en ejecución.",
		"Usa `rc::Weak<T>` / `sync::Weak<T>` con `Rc<T>` / `Arc<T>` ante ciclos.",
	],
	fn4: [
		"(†4) En multihilo exclusivo vive en `static` o `thread::scope` sin `Arc`.",
		"`OnceCell` / `OnceLock` escriben 1 vez; `LazyCell` / `LazyLock` al 1er acceso.",
	],
	ui_theme_label: "Tema",
	ui_theme_system: "System",
	ui_theme_annular: "Annular Eclipse (Dark)",
	ui_theme_midnight: "Midnight Sun (Light)",
	ui_lang_label: "Idioma",
	ui_export_btn: "Exportar / Impr.",
	ui_format: "Formato",
	ui_resolution: "Resolución",
	ui_custom_size: "Personal",
	ui_lock_ratio: "16:9",
	ui_download_action: "Descargar",
	ui_busy_action: "Generando…",
	ui_print_heading: "Imprimir / PDF",
	ui_print_mono: "B/N",
	ui_print_color: "Color",
	ui_print_hint: "Horizontal · Diagrama completo",
	ui_print_action: "Imprimir…",
	ui_reference_toggle: "Tabla",
	ui_copy: "Copiar",
	ui_copied: "Copiado ✓",
	ui_close: "Cerrar",
};

pub const DICT_PT_BR: Dict = Dict {
	subtitle: "Ownership, smart pointers e mutabilidade interior",
	svg_title: "Rust Memory Container Cheat-sheet (Rust 1.100.1)",
	svg_desc: "Fluxograma de decisão para smart pointers e contêineres de sincronização da std do Rust.",
	ref_box_caption: "Referências e Clone-on-Write",
	node_threads: "Threads",
	node_ownership: "Ownership",
	node_allocate: "Alocação",
	node_interior_mut: "Mut. interior",
	node_mutable: "Mutabilidade",
	node_type_init: "Tipo / Init",
	br_single: "<única>",
	br_multiple: "<múltiplas>",
	br_unique: "<exclusivo>",
	br_unique_scoped: "<exclusivo: static/scope>",
	br_shared: "<compartilhado>",
	br_stack: "<stack>",
	br_heap: "<heap>",
	br_not_needed: "<não>",
	br_needed: "<sim>",
	br_immutable: "<imutável>",
	br_cow: "<borrow | CoW>",
	fn1: [
		"(†1) `mut` é palavra-chave de binding/borrow (`let mut x: T`), não um contêiner.",
		"Se o borrow checker bastar, use `T` na stack ou `Box<T>` no heap.",
	],
	fn2: [
		"(†2) `Atomic*`: `bool`, inteiros (`i8..u64`, `*size`) e `AtomicPtr<T>`.",
		"Ops lock-free de 1 valor com `Ordering`; use `Mutex<T>` para múltiplos campos.",
	],
	fn3: [
		"(†3) `Cell<T>` copia/move (`Copy`, `.replace()`); `RefCell<T>` valida em runtime.",
		"Use `rc::Weak<T>` / `sync::Weak<T>` com `Rc<T>` / `Arc<T>` contra ciclos.",
	],
	fn4: [
		"(†4) Em multithread exclusivo usa-se em `static` ou `thread::scope` sem `Arc`.",
		"`OnceCell` / `OnceLock` definem 1 vez; `LazyCell` / `LazyLock` no 1º acesso.",
	],
	ui_theme_label: "Tema",
	ui_theme_system: "System",
	ui_theme_annular: "Annular Eclipse (Dark)",
	ui_theme_midnight: "Midnight Sun (Light)",
	ui_lang_label: "Idioma",
	ui_export_btn: "Exportar / Impr.",
	ui_format: "Formato",
	ui_resolution: "Resolução",
	ui_custom_size: "Personalizado",
	ui_lock_ratio: "16:9",
	ui_download_action: "Baixar",
	ui_busy_action: "Gerando…",
	ui_print_heading: "Imprimir / PDF",
	ui_print_mono: "P&B",
	ui_print_color: "Cor",
	ui_print_hint: "Paisagem · Diagrama completo",
	ui_print_action: "Imprimir…",
	ui_reference_toggle: "Tabela",
	ui_copy: "Copiar",
	ui_copied: "Copiado ✓",
	ui_close: "Fechar",
};
