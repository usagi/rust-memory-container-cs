//! Canonical `1920 × 1080` (16:9) Rust `1.100.1` Memory Container Decision Scene Graph.
//!
//! Drives all outputs from a single planar geometry & semantic model:
//! 1. Self-contained vector SVG (`svg.rs`)
//! 2. Native editable `DrawingML` `PowerPoint` `.pptx` (`pptx.rs`)
//! 3. Accessible prose decision-path reference & Web interactive container inspector.

use crate::{
	i18n::Lang,
	palette::{SemanticRole, ThemeId},
};

/// Canonical 16:9 design canvas width.
pub const CANVAS_WIDTH: f64 = 1920.0;
/// Canonical 16:9 design canvas height.
pub const CANVAS_HEIGHT: f64 = 1080.0;
/// Rust toolchain version represented by this edition of the cheat-sheet.
pub const RUST_EDITION_VERSION: &str = "1.100.1";

// Invariant Rust language & systems/concurrency notation (never machine-translated across languages):
const NODE_RW: &str = "R/W";
const BR_MUT: &str = "<mut>";
const BR_COPY_MOVE: &str = "<Copy | move>";
const BR_BORROW_CHECK: &str = "<& / &mut>";
const BR_ONCE_LAZY: &str = "<once | lazy>";
const BR_ONCE: &str = "<once>";
const BR_ATOMIC_PRIMS: &str = "<bool | int | ptr>";
const BR_EXCLUSIVE_RW: &str = "<reader/writer>";
const BR_READERS_WRITER: &str = "<readers/writer>";
const BR_REF_DEREF: &str = "<&ref | *deref>";

/// Syntax-highlighted monospace token inside a Rust container signature (e.g. `Arc<`, `RwLock`, `<`, `T`, `>>`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SyntaxToken {
	/// Literal Rust syntax text (never translated).
	pub text: &'static str,
	/// Semantic color role for this token.
	pub role: SemanticRole,
}

impl SyntaxToken {
	#[must_use]
	pub const fn new(text: &'static str, role: SemanticRole) -> Self {
		Self { text, role }
	}
}

/// Rectangular decision node box in the flowchart.
#[derive(Debug, Clone)]
pub struct DecisionNode {
	/// Stable machine identifier (never translated, e.g. `"threads"`, `"single-ownership"`).
	pub id: &'static str,
	/// Left X coordinate.
	pub x: f64,
	/// Top Y coordinate.
	pub y: f64,
	/// Box width.
	pub w: f64,
	/// Box height.
	pub h: f64,
	/// Localized title text.
	pub label: &'static str,
	/// Border & accent semantic role.
	pub role: SemanticRole,
}

impl DecisionNode {
	#[must_use]
	pub fn cx(&self) -> f64 {
		self.x + self.w * 0.5
	}

	#[must_use]
	pub fn cy(&self) -> f64 {
		self.y + self.h * 0.5
	}

	#[must_use]
	pub fn right(&self) -> f64 {
		self.x + self.w
	}

	#[must_use]
	pub fn bottom(&self) -> f64 {
		self.y + self.h
	}
}

/// Directed orthogonal connector path (`points.len() >= 2`) ending with a triangular arrowhead at the last point.
#[derive(Debug, Clone)]
pub struct DirectedEdge {
	/// Stable identifier.
	pub id: &'static str,
	/// Polyline vertices `[(x0, y0), ..., (xn, yn)]`.
	pub points: Vec<(f64, f64)>,
	/// Stroke & arrowhead color role.
	pub role: SemanticRole,
	/// Dashed stroke when `true`.
	pub dashed: bool,
	/// Optional branch condition label (e.g. `"<single>"`).
	pub label: Option<EdgeLabel>,
}

/// Positioned branch label attached to a [`DirectedEdge`].
#[derive(Debug, Clone)]
pub struct EdgeLabel {
	/// Localized condition text (e.g. `"<single>"` or `"<単一>"`).
	pub text: &'static str,
	/// Optional untranslated footnote superscript (e.g. `"(†1)"` or `"(†4)"`).
	pub footnote: Option<&'static str>,
	/// Anchor X coordinate (left-aligned).
	pub x: f64,
	/// Baseline Y coordinate.
	pub y: f64,
	/// Text semantic role.
	pub role: SemanticRole,
}

/// Dashed grouping frame (Top-right References/CoW box and Right-hand Containers box).
#[derive(Debug, Clone, Copy)]
pub struct DashedGroup {
	pub id: &'static str,
	pub x: f64,
	pub y: f64,
	pub w: f64,
	pub h: f64,
	pub role: SemanticRole,
	pub caption: Option<&'static str>,
}

/// Footnote block in the top legend area (`†1`..`†4`).
#[derive(Debug, Clone, Copy)]
pub struct FootnoteBlock {
	pub id: &'static str,
	pub x: f64,
	pub y: f64,
	pub w: f64,
	pub h: f64,
	pub lines: [&'static str; 2],
}

/// Right-hand (or top-right reference box) Rust memory container / pointer candidate entry.
#[derive(Debug, Clone)]
pub struct ContainerCandidate {
	/// Stable identifier (e.g. `"cell"`, `"refcell"`, `"arc-rwlock"`, `"cow"`).
	pub id: &'static str,
	/// Plain-text canonical Rust signature (e.g. `"Arc<RwLock<T>>"`).
	pub signature: &'static str,
	/// Syntax-highlighted tokens rendering `signature`.
	pub tokens: &'static [SyntaxToken],
	/// Optional secondary companion type note (e.g. `"+ rc::Weak<T>"`, `"or mut"`).
	pub companion: Option<&'static str>,
	/// Optional footnote marker (e.g. `"(†3)"`).
	pub footnote: Option<&'static str>,
	/// Left X of text anchor.
	pub x: f64,
	/// Vertical center Y of the row.
	pub cy: f64,
	/// Interactive hit-box `(x, y, w, h)` for SVG focus/click selection.
	pub hit_box: (f64, f64, f64, f64),
	/// Official `doc.rust-lang.org/std/...` reference URL.
	pub doc_url: &'static str,
	/// Allocation / thread category badge (`"Stack"`, `"Heap · !Sync"`, `"Static / Scoped · Sync"`, `"Heap · Send + Sync"`, `"Borrow / CoW"`).
	pub placement: &'static str,
	/// Ordered decision path steps leading to this container in the selected language.
	pub decision_path: Vec<String>,
	/// Minimal runnable Rust snippet illustrating idiomatic usage.
	pub code_example: &'static str,
	/// Group frame IDs highlighted for this container's route (`"references-group"` or `"containers-group"`).
	pub route_groups: &'static [&'static str],
	/// Decision node IDs traversed along this container's route.
	pub route_nodes: &'static [&'static str],
	/// Directed edge IDs traversed along this container's route.
	pub route_edges: &'static [&'static str],
	/// Footnote block IDs (`"fn-1"`..`"fn-4"`) directly associated with this container or its path.
	pub route_footnotes: &'static [&'static str],
}

/// Complete resolved `1920 × 1080` diagram scene for a specific `(Lang, ThemeId)` pair.
#[derive(Debug, Clone)]
pub struct DiagramScene {
	pub lang: Lang,
	pub theme: ThemeId,
	pub title: &'static str,
	pub subtitle: &'static str,
	pub svg_title: &'static str,
	pub svg_desc: &'static str,
	pub version_badge: &'static str,
	pub footer_left: &'static str,
	pub footer_right: &'static str,
	pub groups: Vec<DashedGroup>,
	pub footnotes: Vec<FootnoteBlock>,
	pub nodes: Vec<DecisionNode>,
	pub edges: Vec<DirectedEdge>,
	pub containers: Vec<ContainerCandidate>,
	/// Subtle horizontal divider line `(x1, y, x2)` separating single-thread and multi-thread container rows.
	pub thread_divider: (f64, f64, f64),
}

// Static syntax token slices for all 20 Rust std memory containers & references:
const TOK_REF_IMMUT: &[SyntaxToken] = &[SyntaxToken::new("&T ≈ *const T", SemanticRole::Ownership)];
const TOK_REF_MUT: &[SyntaxToken] = &[
	SyntaxToken::new("&", SemanticRole::Ownership),
	SyntaxToken::new("mut ", SemanticRole::Mutability),
	SyntaxToken::new("T ≈ *", SemanticRole::Ownership),
	SyntaxToken::new("mut ", SemanticRole::Mutability),
	SyntaxToken::new("T", SemanticRole::Ownership),
];
const TOK_COW: &[SyntaxToken] = &[
	SyntaxToken::new("Cow<", SemanticRole::Container),
	SyntaxToken::new("'a, B", SemanticRole::Ownership),
	SyntaxToken::new(">", SemanticRole::Container),
];

const TOK_PLAIN_T: &[SyntaxToken] = &[
	SyntaxToken::new("T", SemanticRole::Ownership),
	SyntaxToken::new(" / ", SemanticRole::Secondary),
	SyntaxToken::new("let ", SemanticRole::Secondary),
	SyntaxToken::new("mut ", SemanticRole::Mutability),
	SyntaxToken::new("x: ", SemanticRole::Secondary),
	SyntaxToken::new("T", SemanticRole::Ownership),
];
const TOK_CELL: &[SyntaxToken] = &[
	SyntaxToken::new("Cell<", SemanticRole::Container),
	SyntaxToken::new("T", SemanticRole::Ownership),
	SyntaxToken::new(">", SemanticRole::Container),
];
const TOK_REFCELL: &[SyntaxToken] = &[
	SyntaxToken::new("RefCell<", SemanticRole::Container),
	SyntaxToken::new("T", SemanticRole::Ownership),
	SyntaxToken::new(">", SemanticRole::Container),
];
const TOK_ONCE_LAZY_CELL: &[SyntaxToken] = &[
	SyntaxToken::new("OnceCell<", SemanticRole::Container),
	SyntaxToken::new("T", SemanticRole::Ownership),
	SyntaxToken::new(">", SemanticRole::Container),
	SyntaxToken::new(" / ", SemanticRole::Secondary),
	SyntaxToken::new("LazyCell<", SemanticRole::Container),
	SyntaxToken::new("T", SemanticRole::Ownership),
	SyntaxToken::new(">", SemanticRole::Container),
];
const TOK_BOX: &[SyntaxToken] = &[
	SyntaxToken::new("Box<", SemanticRole::Container),
	SyntaxToken::new("T", SemanticRole::Ownership),
	SyntaxToken::new(">", SemanticRole::Container),
];
const TOK_RC: &[SyntaxToken] = &[
	SyntaxToken::new("Rc<", SemanticRole::Container),
	SyntaxToken::new("T", SemanticRole::Ownership),
	SyntaxToken::new(">", SemanticRole::Container),
];
const TOK_RC_CELL: &[SyntaxToken] = &[
	SyntaxToken::new("Rc<Cell<", SemanticRole::Container),
	SyntaxToken::new("T", SemanticRole::Ownership),
	SyntaxToken::new(">>", SemanticRole::Container),
];
const TOK_RC_REFCELL: &[SyntaxToken] = &[
	SyntaxToken::new("Rc<RefCell<", SemanticRole::Container),
	SyntaxToken::new("T", SemanticRole::Ownership),
	SyntaxToken::new(">>", SemanticRole::Container),
];
const TOK_RC_ONCECELL: &[SyntaxToken] = &[
	SyntaxToken::new("Rc<OnceCell<", SemanticRole::Container),
	SyntaxToken::new("T", SemanticRole::Ownership),
	SyntaxToken::new(">>", SemanticRole::Container),
];
const TOK_ONCE_LAZY_LOCK: &[SyntaxToken] = &[
	SyntaxToken::new("OnceLock<", SemanticRole::Container),
	SyntaxToken::new("T", SemanticRole::Ownership),
	SyntaxToken::new(">", SemanticRole::Container),
	SyntaxToken::new(" / ", SemanticRole::Secondary),
	SyntaxToken::new("LazyLock<", SemanticRole::Container),
	SyntaxToken::new("T", SemanticRole::Ownership),
	SyntaxToken::new(">", SemanticRole::Container),
];
const TOK_ATOMIC: &[SyntaxToken] = &[
	SyntaxToken::new("Atomic", SemanticRole::Mutability),
	SyntaxToken::new("*", SemanticRole::Ownership),
];
const TOK_MUTEX: &[SyntaxToken] = &[
	SyntaxToken::new("Mutex<", SemanticRole::Thread),
	SyntaxToken::new("T", SemanticRole::Ownership),
	SyntaxToken::new(">", SemanticRole::Thread),
];
const TOK_RWLOCK: &[SyntaxToken] = &[
	SyntaxToken::new("RwLock<", SemanticRole::Thread),
	SyntaxToken::new("T", SemanticRole::Ownership),
	SyntaxToken::new(">", SemanticRole::Thread),
];
const TOK_ARC: &[SyntaxToken] = &[
	SyntaxToken::new("Arc<", SemanticRole::Container),
	SyntaxToken::new("T", SemanticRole::Ownership),
	SyntaxToken::new(">", SemanticRole::Container),
];
const TOK_ARC_ATOMIC: &[SyntaxToken] = &[
	SyntaxToken::new("Arc<", SemanticRole::Container),
	SyntaxToken::new("Atomic", SemanticRole::Mutability),
	SyntaxToken::new("*", SemanticRole::Ownership),
	SyntaxToken::new(">", SemanticRole::Container),
];
const TOK_ARC_MUTEX: &[SyntaxToken] = &[
	SyntaxToken::new("Arc<", SemanticRole::Container),
	SyntaxToken::new("Mutex<", SemanticRole::Thread),
	SyntaxToken::new("T", SemanticRole::Ownership),
	SyntaxToken::new(">", SemanticRole::Thread),
	SyntaxToken::new(">", SemanticRole::Container),
];
const TOK_ARC_RWLOCK: &[SyntaxToken] = &[
	SyntaxToken::new("Arc<", SemanticRole::Container),
	SyntaxToken::new("RwLock<", SemanticRole::Thread),
	SyntaxToken::new("T", SemanticRole::Ownership),
	SyntaxToken::new(">", SemanticRole::Thread),
	SyntaxToken::new(">", SemanticRole::Container),
];

impl DiagramScene {
	/// Builds the complete `1920 × 1080` [`DiagramScene`] for `lang` and `theme`.
	#[allow(clippy::too_many_lines)]
	#[must_use]
	pub fn build(lang: Lang, theme: ThemeId) -> Self {
		let d = lang.dict();

		// Row Y centers: 9 single-thread rows (280..=616, step 42) + 8 multi-thread rows (672..=980, step 44)
		let single_y = |idx: u16| 280.0 + f64::from(idx) * 42.0;
		let multi_y = |idx: u16| 672.0 + f64::from(idx) * 44.0;

		let groups = vec![
			DashedGroup {
				id: "references-group",
				x: 1364.0,
				y: 84.0,
				w: 520.0,
				h: 146.0,
				role: SemanticRole::Ownership,
				caption: Some(d.ref_box_caption),
			},
			DashedGroup {
				id: "containers-group",
				x: 1480.0,
				y: 254.0,
				w: 404.0,
				h: 758.0,
				role: SemanticRole::Ownership,
				caption: None,
			},
		];

		let footnotes = vec![
			FootnoteBlock {
				id: "fn-1",
				x: 36.0,
				y: 84.0,
				w: 624.0,
				h: 64.0,
				lines: d.fn1,
			},
			FootnoteBlock {
				id: "fn-2",
				x: 36.0,
				y: 158.0,
				w: 624.0,
				h: 64.0,
				lines: d.fn2,
			},
			FootnoteBlock {
				id: "fn-3",
				x: 682.0,
				y: 84.0,
				w: 662.0,
				h: 64.0,
				lines: d.fn3,
			},
			FootnoteBlock {
				id: "fn-4",
				x: 682.0,
				y: 158.0,
				w: 662.0,
				h: 64.0,
				lines: d.fn4,
			},
		];

		let n_threads = DecisionNode {
			id: "threads",
			x: 36.0,
			y: 619.0,
			w: 136.0,
			h: 46.0,
			label: d.node_threads,
			role: SemanticRole::Thread,
		};
		let n_own_single = DecisionNode {
			id: "single-ownership",
			x: 292.0,
			y: 404.0,
			w: 168.0,
			h: 46.0,
			label: d.node_ownership,
			role: SemanticRole::Ownership,
		};
		let n_alloc = DecisionNode {
			id: "allocate",
			x: 596.0,
			y: 341.0,
			w: 168.0,
			h: 46.0,
			label: d.node_allocate,
			role: SemanticRole::Ownership,
		};
		let n_interior = DecisionNode {
			id: "interior-mutability",
			x: 876.0,
			y: 258.0,
			w: 192.0,
			h: 44.0,
			label: d.node_interior_mut,
			role: SemanticRole::Mutability,
		};
		let n_single_uniq_type = DecisionNode {
			id: "single-unique-access",
			x: 1096.0,
			y: 342.0,
			w: 176.0,
			h: 44.0,
			label: d.node_type_init,
			role: SemanticRole::TypeCond,
		};
		let n_single_mut = DecisionNode {
			id: "single-shared-mutable",
			x: 596.0,
			y: 467.0,
			w: 168.0,
			h: 46.0,
			label: d.node_mutable,
			role: SemanticRole::Mutability,
		};
		let n_single_shared_type = DecisionNode {
			id: "single-shared-access",
			x: 1096.0,
			y: 552.0,
			w: 176.0,
			h: 44.0,
			label: d.node_type_init,
			role: SemanticRole::TypeCond,
		};

		let n_own_multi = DecisionNode {
			id: "multi-ownership",
			x: 292.0,
			y: 787.0,
			w: 168.0,
			h: 46.0,
			label: d.node_ownership,
			role: SemanticRole::Ownership,
		};
		let n_multi_uniq_rw = DecisionNode {
			id: "multi-unique-rw",
			x: 876.0,
			y: 716.0,
			w: 192.0,
			h: 44.0,
			label: NODE_RW,
			role: SemanticRole::Access,
		};
		let n_multi_mut = DecisionNode {
			id: "multi-shared-mutable",
			x: 596.0,
			y: 825.0,
			w: 168.0,
			h: 46.0,
			label: d.node_mutable,
			role: SemanticRole::Mutability,
		};
		let n_multi_shared_rw = DecisionNode {
			id: "multi-shared-rw",
			x: 876.0,
			y: 914.0,
			w: 192.0,
			h: 44.0,
			label: NODE_RW,
			role: SemanticRole::Access,
		};

		let x_target = 1478.0;

		let edges = vec![
			// Top-right reference box internal arrows & link down into container box
			DirectedEdge {
				id: "ref-immut",
				points: vec![(1382.0, 132.0), (1564.0, 132.0)],
				role: SemanticRole::Secondary,
				dashed: true,
				label: Some(EdgeLabel {
					text: d.br_immutable,
					footnote: None,
					x: 1384.0,
					y: 124.0,
					role: SemanticRole::Secondary,
				}),
			},
			DirectedEdge {
				id: "ref-mut",
				points: vec![(1382.0, 168.0), (1564.0, 168.0)],
				role: SemanticRole::Mutability,
				dashed: true,
				label: Some(EdgeLabel {
					text: BR_MUT,
					footnote: Some("(†1)"),
					x: 1384.0,
					y: 160.0,
					role: SemanticRole::Mutability,
				}),
			},
			DirectedEdge {
				id: "ref-cow",
				points: vec![(1382.0, 204.0), (1564.0, 204.0)],
				role: SemanticRole::TypeCond,
				dashed: true,
				label: Some(EdgeLabel {
					text: d.br_cow,
					footnote: None,
					x: 1384.0,
					y: 196.0,
					role: SemanticRole::TypeCond,
				}),
			},
			DirectedEdge {
				id: "ref-to-containers",
				points: vec![(1682.0, 230.0), (1682.0, 254.0)],
				role: SemanticRole::Ownership,
				dashed: true,
				label: Some(EdgeLabel {
					text: BR_REF_DEREF,
					footnote: None,
					x: 1694.0,
					y: 247.0,
					role: SemanticRole::Ownership,
				}),
			},
			// Threads -> Single / Multiple Ownership
			DirectedEdge {
				id: "threads-single",
				points: vec![
					(n_threads.cx(), n_threads.y),
					(n_threads.cx(), n_own_single.cy()),
					(n_own_single.x, n_own_single.cy()),
				],
				role: SemanticRole::Secondary,
				dashed: false,
				label: Some(EdgeLabel {
					text: d.br_single,
					footnote: None,
					x: 118.0,
					y: n_own_single.cy() - 10.0,
					role: SemanticRole::Secondary,
				}),
			},
			DirectedEdge {
				id: "threads-multiple",
				points: vec![
					(n_threads.cx(), n_threads.bottom()),
					(n_threads.cx(), n_own_multi.cy()),
					(n_own_multi.x, n_own_multi.cy()),
				],
				role: SemanticRole::Thread,
				dashed: false,
				label: Some(EdgeLabel {
					text: d.br_multiple,
					footnote: None,
					x: 118.0,
					y: n_own_multi.cy() + 24.0,
					role: SemanticRole::Thread,
				}),
			},
			// Single Ownership -> Unique (Allocate) / Shared (Mutable)
			DirectedEdge {
				id: "single-own-unique",
				points: vec![
					(n_own_single.cx(), n_own_single.y),
					(n_own_single.cx(), n_alloc.cy()),
					(n_alloc.x, n_alloc.cy()),
				],
				role: SemanticRole::Secondary,
				dashed: false,
				label: Some(EdgeLabel {
					text: d.br_unique,
					footnote: None,
					x: 392.0,
					y: n_alloc.cy() - 10.0,
					role: SemanticRole::Secondary,
				}),
			},
			DirectedEdge {
				id: "single-own-shared",
				points: vec![
					(n_own_single.cx(), n_own_single.bottom()),
					(n_own_single.cx(), n_single_mut.cy()),
					(n_single_mut.x, n_single_mut.cy()),
				],
				role: SemanticRole::Ownership,
				dashed: false,
				label: Some(EdgeLabel {
					text: d.br_shared,
					footnote: None,
					x: 392.0,
					y: n_single_mut.cy() + 22.0,
					role: SemanticRole::Ownership,
				}),
			},
			// Allocate -> Stack (Interior-mut) / Heap (Box<T>)
			DirectedEdge {
				id: "alloc-stack",
				points: vec![
					(n_alloc.cx(), n_alloc.y),
					(n_alloc.cx(), n_interior.cy()),
					(n_interior.x, n_interior.cy()),
				],
				role: SemanticRole::Secondary,
				dashed: false,
				label: Some(EdgeLabel {
					text: d.br_stack,
					footnote: None,
					x: 696.0,
					y: n_interior.cy() - 10.0,
					role: SemanticRole::Secondary,
				}),
			},
			DirectedEdge {
				id: "alloc-heap",
				points: vec![
					(n_alloc.cx(), n_alloc.bottom()),
					(n_alloc.cx(), single_y(4)),
					(x_target, single_y(4)),
				],
				role: SemanticRole::Ownership,
				dashed: false,
				label: Some(EdgeLabel {
					text: d.br_heap,
					footnote: None,
					x: 696.0,
					y: single_y(4) - 9.0,
					role: SemanticRole::Ownership,
				}),
			},
			// Interior-mutability -> Not needed (T) / Needed (Access/Init)
			DirectedEdge {
				id: "interior-not-needed",
				points: vec![(n_interior.right(), single_y(0)), (x_target, single_y(0))],
				role: SemanticRole::Secondary,
				dashed: false,
				label: Some(EdgeLabel {
					text: d.br_not_needed,
					footnote: None,
					x: 1084.0,
					y: single_y(0) - 9.0,
					role: SemanticRole::Secondary,
				}),
			},
			DirectedEdge {
				id: "interior-needed",
				points: vec![
					(n_interior.cx(), n_interior.bottom()),
					(n_interior.cx(), n_single_uniq_type.cy()),
					(n_single_uniq_type.x, n_single_uniq_type.cy()),
				],
				role: SemanticRole::Mutability,
				dashed: false,
				label: Some(EdgeLabel {
					text: d.br_needed,
					footnote: None,
					x: 988.0,
					y: n_single_uniq_type.cy() + 22.0,
					role: SemanticRole::Mutability,
				}),
			},
			// Single-Unique Access/Init -> Cell / RefCell / OnceCell & LazyCell
			DirectedEdge {
				id: "single-uniq-cell",
				points: vec![
					(n_single_uniq_type.right(), n_single_uniq_type.cy()),
					(1290.0, n_single_uniq_type.cy()),
					(1290.0, single_y(1)),
					(x_target, single_y(1)),
				],
				role: SemanticRole::TypeCond,
				dashed: false,
				label: Some(EdgeLabel {
					text: BR_COPY_MOVE,
					footnote: None,
					x: 1302.0,
					y: single_y(1) - 8.0,
					role: SemanticRole::TypeCond,
				}),
			},
			DirectedEdge {
				id: "single-uniq-refcell",
				points: vec![(n_single_uniq_type.right(), single_y(2)), (x_target, single_y(2))],
				role: SemanticRole::Secondary,
				dashed: false,
				label: Some(EdgeLabel {
					text: BR_BORROW_CHECK,
					footnote: None,
					x: 1302.0,
					y: single_y(2) - 8.0,
					role: SemanticRole::Secondary,
				}),
			},
			DirectedEdge {
				id: "single-uniq-once",
				points: vec![
					(n_single_uniq_type.right(), n_single_uniq_type.cy()),
					(1290.0, n_single_uniq_type.cy()),
					(1290.0, single_y(3)),
					(x_target, single_y(3)),
				],
				role: SemanticRole::TypeCond,
				dashed: false,
				label: Some(EdgeLabel {
					text: BR_ONCE_LAZY,
					footnote: None,
					x: 1302.0,
					y: single_y(3) - 8.0,
					role: SemanticRole::TypeCond,
				}),
			},
			// Single-Shared Mutable -> Immutable (Rc<T>) / Mut (Access/Init)
			DirectedEdge {
				id: "single-shared-immut",
				points: vec![(n_single_mut.right(), single_y(5)), (x_target, single_y(5))],
				role: SemanticRole::Secondary,
				dashed: false,
				label: Some(EdgeLabel {
					text: d.br_immutable,
					footnote: None,
					x: 782.0,
					y: single_y(5) - 9.0,
					role: SemanticRole::Secondary,
				}),
			},
			DirectedEdge {
				id: "single-shared-mut",
				points: vec![
					(n_single_mut.cx(), n_single_mut.bottom()),
					(n_single_mut.cx(), n_single_shared_type.cy()),
					(n_single_shared_type.x, n_single_shared_type.cy()),
				],
				role: SemanticRole::Mutability,
				dashed: false,
				label: Some(EdgeLabel {
					text: BR_MUT,
					footnote: None,
					x: 696.0,
					y: n_single_shared_type.cy() + 22.0,
					role: SemanticRole::Mutability,
				}),
			},
			// Single-Shared Access/Init -> Rc<Cell> / Rc<RefCell> / Rc<OnceCell>
			DirectedEdge {
				id: "single-shared-cell",
				points: vec![
					(n_single_shared_type.right(), n_single_shared_type.cy()),
					(1290.0, n_single_shared_type.cy()),
					(1290.0, single_y(6)),
					(x_target, single_y(6)),
				],
				role: SemanticRole::TypeCond,
				dashed: false,
				label: Some(EdgeLabel {
					text: BR_COPY_MOVE,
					footnote: None,
					x: 1302.0,
					y: single_y(6) - 8.0,
					role: SemanticRole::TypeCond,
				}),
			},
			DirectedEdge {
				id: "single-shared-refcell",
				points: vec![(n_single_shared_type.right(), single_y(7)), (x_target, single_y(7))],
				role: SemanticRole::Secondary,
				dashed: false,
				label: Some(EdgeLabel {
					text: BR_BORROW_CHECK,
					footnote: None,
					x: 1302.0,
					y: single_y(7) - 8.0,
					role: SemanticRole::Secondary,
				}),
			},
			DirectedEdge {
				id: "single-shared-once",
				points: vec![
					(n_single_shared_type.right(), n_single_shared_type.cy()),
					(1290.0, n_single_shared_type.cy()),
					(1290.0, single_y(8)),
					(x_target, single_y(8)),
				],
				role: SemanticRole::TypeCond,
				dashed: false,
				label: Some(EdgeLabel {
					text: BR_ONCE,
					footnote: None,
					x: 1302.0,
					y: single_y(8) - 8.0,
					role: SemanticRole::TypeCond,
				}),
			},
			// Multi Ownership -> Unique (Sync / R-W) / Shared (Mutable)
			DirectedEdge {
				id: "multi-own-unique",
				points: vec![
					(n_own_multi.cx(), n_own_multi.y),
					(n_own_multi.cx(), n_multi_uniq_rw.cy()),
					(n_multi_uniq_rw.x, n_multi_uniq_rw.cy()),
				],
				role: SemanticRole::Secondary,
				dashed: false,
				label: Some(EdgeLabel {
					text: d.br_unique_scoped,
					footnote: Some("(†4)"),
					x: 392.0,
					y: n_multi_uniq_rw.cy() - 10.0,
					role: SemanticRole::Secondary,
				}),
			},
			DirectedEdge {
				id: "multi-own-shared",
				points: vec![
					(n_own_multi.cx(), n_own_multi.bottom()),
					(n_own_multi.cx(), n_multi_mut.cy()),
					(n_multi_mut.x, n_multi_mut.cy()),
				],
				role: SemanticRole::Ownership,
				dashed: false,
				label: Some(EdgeLabel {
					text: d.br_shared,
					footnote: None,
					x: 392.0,
					y: n_multi_mut.cy() + 22.0,
					role: SemanticRole::Ownership,
				}),
			},
			// Multi-Unique Sync/R-W -> OnceLock/LazyLock, Atomic*, Mutex, RwLock
			DirectedEdge {
				id: "multi-uniq-oncelock",
				points: vec![
					(n_multi_uniq_rw.right(), n_multi_uniq_rw.cy()),
					(1108.0, n_multi_uniq_rw.cy()),
					(1108.0, multi_y(0)),
					(x_target, multi_y(0)),
				],
				role: SemanticRole::TypeCond,
				dashed: false,
				label: Some(EdgeLabel {
					text: BR_ONCE_LAZY,
					footnote: None,
					x: 1126.0,
					y: multi_y(0) - 8.0,
					role: SemanticRole::TypeCond,
				}),
			},
			DirectedEdge {
				id: "multi-uniq-atomic",
				points: vec![
					(n_multi_uniq_rw.right(), n_multi_uniq_rw.cy()),
					(1108.0, n_multi_uniq_rw.cy()),
					(1108.0, multi_y(1)),
					(x_target, multi_y(1)),
				],
				role: SemanticRole::TypeCond,
				dashed: false,
				label: Some(EdgeLabel {
					text: BR_ATOMIC_PRIMS,
					footnote: None,
					x: 1126.0,
					y: multi_y(1) - 8.0,
					role: SemanticRole::TypeCond,
				}),
			},
			DirectedEdge {
				id: "multi-uniq-mutex",
				points: vec![
					(n_multi_uniq_rw.right(), n_multi_uniq_rw.cy()),
					(1108.0, n_multi_uniq_rw.cy()),
					(1108.0, multi_y(2)),
					(x_target, multi_y(2)),
				],
				role: SemanticRole::Secondary,
				dashed: false,
				label: Some(EdgeLabel {
					text: BR_EXCLUSIVE_RW,
					footnote: None,
					x: 1126.0,
					y: multi_y(2) - 8.0,
					role: SemanticRole::Secondary,
				}),
			},
			DirectedEdge {
				id: "multi-uniq-rwlock",
				points: vec![
					(n_multi_uniq_rw.right(), n_multi_uniq_rw.cy()),
					(1108.0, n_multi_uniq_rw.cy()),
					(1108.0, multi_y(3)),
					(x_target, multi_y(3)),
				],
				role: SemanticRole::Access,
				dashed: false,
				label: Some(EdgeLabel {
					text: BR_READERS_WRITER,
					footnote: None,
					x: 1126.0,
					y: multi_y(3) - 8.0,
					role: SemanticRole::Access,
				}),
			},
			// Multi-Shared Mutable -> Immutable (Arc<T>) / Mut (Sync / R-W)
			DirectedEdge {
				id: "multi-shared-immut",
				points: vec![(n_multi_mut.right(), multi_y(4)), (x_target, multi_y(4))],
				role: SemanticRole::Secondary,
				dashed: false,
				label: Some(EdgeLabel {
					text: d.br_immutable,
					footnote: None,
					x: 782.0,
					y: multi_y(4) - 9.0,
					role: SemanticRole::Secondary,
				}),
			},
			DirectedEdge {
				id: "multi-shared-mut",
				points: vec![
					(n_multi_mut.cx(), n_multi_mut.bottom()),
					(n_multi_mut.cx(), n_multi_shared_rw.cy()),
					(n_multi_shared_rw.x, n_multi_shared_rw.cy()),
				],
				role: SemanticRole::Mutability,
				dashed: false,
				label: Some(EdgeLabel {
					text: BR_MUT,
					footnote: None,
					x: 696.0,
					y: n_multi_shared_rw.cy() + 22.0,
					role: SemanticRole::Mutability,
				}),
			},
			// Multi-Shared Sync/R-W -> Arc<Atomic*>, Arc<Mutex<T>>, Arc<RwLock<T>>
			DirectedEdge {
				id: "multi-shared-atomic",
				points: vec![
					(n_multi_shared_rw.right(), n_multi_shared_rw.cy()),
					(1108.0, n_multi_shared_rw.cy()),
					(1108.0, multi_y(5)),
					(x_target, multi_y(5)),
				],
				role: SemanticRole::TypeCond,
				dashed: false,
				label: Some(EdgeLabel {
					text: BR_ATOMIC_PRIMS,
					footnote: None,
					x: 1126.0,
					y: multi_y(5) - 8.0,
					role: SemanticRole::TypeCond,
				}),
			},
			DirectedEdge {
				id: "multi-shared-mutex",
				points: vec![(n_multi_shared_rw.right(), multi_y(6)), (x_target, multi_y(6))],
				role: SemanticRole::Secondary,
				dashed: false,
				label: Some(EdgeLabel {
					text: BR_EXCLUSIVE_RW,
					footnote: None,
					x: 1126.0,
					y: multi_y(6) - 8.0,
					role: SemanticRole::Secondary,
				}),
			},
			DirectedEdge {
				id: "multi-shared-rwlock",
				points: vec![
					(n_multi_shared_rw.right(), n_multi_shared_rw.cy()),
					(1108.0, n_multi_shared_rw.cy()),
					(1108.0, multi_y(7)),
					(x_target, multi_y(7)),
				],
				role: SemanticRole::Access,
				dashed: false,
				label: Some(EdgeLabel {
					text: BR_READERS_WRITER,
					footnote: None,
					x: 1126.0,
					y: multi_y(7) - 8.0,
					role: SemanticRole::Access,
				}),
			},
		];

		let nodes = vec![
			n_threads,
			n_own_single,
			n_alloc,
			n_interior,
			n_single_uniq_type,
			n_single_mut,
			n_single_shared_type,
			n_own_multi,
			n_multi_uniq_rw,
			n_multi_mut,
			n_multi_shared_rw,
		];

		let path = |steps: &[&str]| -> Vec<String> { steps.iter().map(|s| (*s).to_owned()).collect() };

		let cx_row = 1496.0;
		let row_hit = |cy: f64| (1486.0, cy - 19.0, 392.0, 38.0);
		let ref_hit = |cy: f64| (1568.0, cy - 16.0, 308.0, 32.0);

		let containers = vec![
			// Top-right References & CoW (3 items)
			ContainerCandidate {
				id: "ref-shared",
				signature: "&T ≈ *const T",
				tokens: TOK_REF_IMMUT,
				companion: None,
				footnote: None,
				x: 1574.0,
				cy: 132.0,
				hit_box: ref_hit(132.0),
				doc_url: "https://doc.rust-lang.org/std/primitive.reference.html",
				placement: "Borrow · Copy",
				decision_path: path(&[d.ref_box_caption, d.br_immutable]),
				code_example: "fn read_len(s: &str) -> usize {\n    s.len()\n}",
				route_groups: &["references-group"],
				route_nodes: &[],
				route_edges: &["ref-immut", "ref-to-containers"],
				route_footnotes: &[],
			},
			ContainerCandidate {
				id: "ref-mut",
				signature: "&mut T ≈ *mut T",
				tokens: TOK_REF_MUT,
				companion: None,
				footnote: Some("(†1)"),
				x: 1574.0,
				cy: 168.0,
				hit_box: ref_hit(168.0),
				doc_url: "https://doc.rust-lang.org/std/primitive.reference.html",
				placement: "Exclusive Borrow",
				decision_path: path(&[d.ref_box_caption, BR_MUT]),
				code_example: "fn push_bang(s: &mut String) {\n    s.push('!');\n}",
				route_groups: &["references-group"],
				route_nodes: &[],
				route_edges: &["ref-mut", "ref-to-containers"],
				route_footnotes: &["fn-1"],
			},
			ContainerCandidate {
				id: "cow",
				signature: "Cow<'a, B>",
				tokens: TOK_COW,
				companion: None,
				footnote: None,
				x: 1574.0,
				cy: 204.0,
				hit_box: ref_hit(204.0),
				doc_url: "https://doc.rust-lang.org/std/borrow/enum.Cow.html",
				placement: "Borrow or Owned (CoW)",
				decision_path: path(&[d.ref_box_caption, d.br_cow]),
				code_example: "use std::borrow::Cow;\n\nfn sanitize(s: &str) -> Cow<'_, str> {\n    if s.contains('\\r') { Cow::Owned(s.replace('\\r', \"\")) } else { Cow::Borrowed(s) }\n}",
				route_groups: &["references-group"],
				route_nodes: &[],
				route_edges: &["ref-cow", "ref-to-containers"],
				route_footnotes: &[],
			},
			// Right-hand Candidate Column: Single-Thread (9 rows)
			ContainerCandidate {
				id: "stack-t",
				signature: "T / let mut x: T",
				tokens: TOK_PLAIN_T,
				companion: None,
				footnote: Some("(†1)"),
				x: cx_row,
				cy: single_y(0),
				hit_box: row_hit(single_y(0)),
				doc_url: "https://doc.rust-lang.org/std/keyword.mut.html",
				placement: "Stack · Zero-cost",
				decision_path: path(&[
					d.node_threads,
					d.br_single,
					d.node_ownership,
					d.br_unique,
					d.node_allocate,
					d.br_stack,
					d.node_interior_mut,
					d.br_not_needed,
				]),
				code_example: "let mut counter: u64 = 0;\ncounter += 1;",
				route_groups: &["containers-group"],
				route_nodes: &["threads", "single-ownership", "allocate", "interior-mutability"],
				route_edges: &["threads-single", "single-own-unique", "alloc-stack", "interior-not-needed"],
				route_footnotes: &["fn-1"],
			},
			ContainerCandidate {
				id: "cell",
				signature: "Cell<T>",
				tokens: TOK_CELL,
				companion: None,
				footnote: Some("(†3)"),
				x: cx_row,
				cy: single_y(1),
				hit_box: row_hit(single_y(1)),
				doc_url: "https://doc.rust-lang.org/std/cell/struct.Cell.html",
				placement: "Inline · !Sync · Zero-overhead",
				decision_path: path(&[
					d.node_threads,
					d.br_single,
					d.node_ownership,
					d.br_unique,
					d.node_allocate,
					d.br_stack,
					d.node_interior_mut,
					d.br_needed,
					BR_COPY_MOVE,
				]),
				code_example: "use std::cell::Cell;\n\nlet hits = Cell::new(0_u32);\nhits.set(hits.get() + 1);",
				route_groups: &["containers-group"],
				route_nodes: &[
					"threads",
					"single-ownership",
					"allocate",
					"interior-mutability",
					"single-unique-access",
				],
				route_edges: &[
					"threads-single",
					"single-own-unique",
					"alloc-stack",
					"interior-needed",
					"single-uniq-cell",
				],
				route_footnotes: &["fn-3"],
			},
			ContainerCandidate {
				id: "refcell",
				signature: "RefCell<T>",
				tokens: TOK_REFCELL,
				companion: None,
				footnote: Some("(†3)"),
				x: cx_row,
				cy: single_y(2),
				hit_box: row_hit(single_y(2)),
				doc_url: "https://doc.rust-lang.org/std/cell/struct.RefCell.html",
				placement: "Inline · !Sync · Runtime borrow",
				decision_path: path(&[
					d.node_threads,
					d.br_single,
					d.node_ownership,
					d.br_unique,
					d.node_allocate,
					d.br_stack,
					d.node_interior_mut,
					d.br_needed,
					BR_BORROW_CHECK,
				]),
				code_example: "use std::cell::RefCell;\n\nlet log = RefCell::new(Vec::new());\nlog.borrow_mut().push(\"ready\");",
				route_groups: &["containers-group"],
				route_nodes: &[
					"threads",
					"single-ownership",
					"allocate",
					"interior-mutability",
					"single-unique-access",
				],
				route_edges: &[
					"threads-single",
					"single-own-unique",
					"alloc-stack",
					"interior-needed",
					"single-uniq-refcell",
				],
				route_footnotes: &["fn-3"],
			},
			ContainerCandidate {
				id: "once-lazy-cell",
				signature: "OnceCell<T> / LazyCell<T>",
				tokens: TOK_ONCE_LAZY_CELL,
				companion: None,
				footnote: Some("(†4)"),
				x: cx_row,
				cy: single_y(3),
				hit_box: row_hit(single_y(3)),
				doc_url: "https://doc.rust-lang.org/std/cell/struct.OnceCell.html",
				placement: "Inline · !Sync · One-time init",
				decision_path: path(&[
					d.node_threads,
					d.br_single,
					d.node_ownership,
					d.br_unique,
					d.node_allocate,
					d.br_stack,
					d.node_interior_mut,
					d.br_needed,
					BR_ONCE_LAZY,
				]),
				code_example: "use std::cell::{LazyCell, OnceCell};\n\nlet once = OnceCell::new();\nlet _ = once.set(42);\nlet lazy = LazyCell::new(|| String::from(\"computed\"));",
				route_groups: &["containers-group"],
				route_nodes: &[
					"threads",
					"single-ownership",
					"allocate",
					"interior-mutability",
					"single-unique-access",
				],
				route_edges: &[
					"threads-single",
					"single-own-unique",
					"alloc-stack",
					"interior-needed",
					"single-uniq-once",
				],
				route_footnotes: &["fn-4"],
			},
			ContainerCandidate {
				id: "box",
				signature: "Box<T>",
				tokens: TOK_BOX,
				companion: Some("(or mut)"),
				footnote: Some("(†1)"),
				x: cx_row,
				cy: single_y(4),
				hit_box: row_hit(single_y(4)),
				doc_url: "https://doc.rust-lang.org/std/boxed/struct.Box.html",
				placement: "Heap · Unique owner",
				decision_path: path(&[
					d.node_threads,
					d.br_single,
					d.node_ownership,
					d.br_unique,
					d.node_allocate,
					d.br_heap,
				]),
				code_example: "let mut buf = Box::new([0_u8; 4096]);\nbuf[0] = 0xFF;",
				route_groups: &["containers-group"],
				route_nodes: &["threads", "single-ownership", "allocate"],
				route_edges: &["threads-single", "single-own-unique", "alloc-heap"],
				route_footnotes: &["fn-1"],
			},
			ContainerCandidate {
				id: "rc",
				signature: "Rc<T>",
				tokens: TOK_RC,
				companion: Some("(+ rc::Weak<T>)"),
				footnote: Some("(†3)"),
				x: cx_row,
				cy: single_y(5),
				hit_box: row_hit(single_y(5)),
				doc_url: "https://doc.rust-lang.org/std/rc/struct.Rc.html",
				placement: "Heap · !Send · !Sync",
				decision_path: path(&[
					d.node_threads,
					d.br_single,
					d.node_ownership,
					d.br_shared,
					d.node_mutable,
					d.br_immutable,
				]),
				code_example: "use std::rc::Rc;\n\nlet shared = Rc::new(String::from(\"config\"));\nlet weak = Rc::downgrade(&shared);",
				route_groups: &["containers-group"],
				route_nodes: &["threads", "single-ownership", "single-shared-mutable"],
				route_edges: &["threads-single", "single-own-shared", "single-shared-immut"],
				route_footnotes: &["fn-3"],
			},
			ContainerCandidate {
				id: "rc-cell",
				signature: "Rc<Cell<T>>",
				tokens: TOK_RC_CELL,
				companion: None,
				footnote: Some("(†3)"),
				x: cx_row,
				cy: single_y(6),
				hit_box: row_hit(single_y(6)),
				doc_url: "https://doc.rust-lang.org/std/cell/struct.Cell.html",
				placement: "Heap · Shared !Sync · Copy/move",
				decision_path: path(&[
					d.node_threads,
					d.br_single,
					d.node_ownership,
					d.br_shared,
					d.node_mutable,
					BR_MUT,
					BR_COPY_MOVE,
				]),
				code_example: "use std::{cell::Cell, rc::Rc};\n\nlet state = Rc::new(Cell::new(false));\nstate.set(true);",
				route_groups: &["containers-group"],
				route_nodes: &["threads", "single-ownership", "single-shared-mutable", "single-shared-access"],
				route_edges: &["threads-single", "single-own-shared", "single-shared-mut", "single-shared-cell"],
				route_footnotes: &["fn-3"],
			},
			ContainerCandidate {
				id: "rc-refcell",
				signature: "Rc<RefCell<T>>",
				tokens: TOK_RC_REFCELL,
				companion: None,
				footnote: Some("(†3)"),
				x: cx_row,
				cy: single_y(7),
				hit_box: row_hit(single_y(7)),
				doc_url: "https://doc.rust-lang.org/std/cell/struct.RefCell.html",
				placement: "Heap · Shared !Sync · Dynamic &mut",
				decision_path: path(&[
					d.node_threads,
					d.br_single,
					d.node_ownership,
					d.br_shared,
					d.node_mutable,
					BR_MUT,
					BR_BORROW_CHECK,
				]),
				code_example: "use std::{cell::RefCell, rc::Rc};\n\nlet nodes = Rc::new(RefCell::new(vec![1, 2]));\nnodes.borrow_mut().push(3);",
				route_groups: &["containers-group"],
				route_nodes: &["threads", "single-ownership", "single-shared-mutable", "single-shared-access"],
				route_edges: &["threads-single", "single-own-shared", "single-shared-mut", "single-shared-refcell"],
				route_footnotes: &["fn-3"],
			},
			ContainerCandidate {
				id: "rc-oncecell",
				signature: "Rc<OnceCell<T>>",
				tokens: TOK_RC_ONCECELL,
				companion: None,
				footnote: Some("(†4)"),
				x: cx_row,
				cy: single_y(8),
				hit_box: row_hit(single_y(8)),
				doc_url: "https://doc.rust-lang.org/std/cell/struct.OnceCell.html",
				placement: "Heap · Shared !Sync · Deferred init",
				decision_path: path(&[
					d.node_threads,
					d.br_single,
					d.node_ownership,
					d.br_shared,
					d.node_mutable,
					BR_MUT,
					BR_ONCE,
				]),
				code_example: "use std::{cell::OnceCell, rc::Rc};\n\nlet slot = Rc::new(OnceCell::new());\nlet _ = slot.set(\"initialized\");",
				route_groups: &["containers-group"],
				route_nodes: &["threads", "single-ownership", "single-shared-mutable", "single-shared-access"],
				route_edges: &["threads-single", "single-own-shared", "single-shared-mut", "single-shared-once"],
				route_footnotes: &["fn-4"],
			},
			// Right-hand Candidate Column: Multi-Thread (8 rows)
			ContainerCandidate {
				id: "once-lazy-lock",
				signature: "OnceLock<T> / LazyLock<T>",
				tokens: TOK_ONCE_LAZY_LOCK,
				companion: None,
				footnote: Some("(†4)"),
				x: cx_row,
				cy: multi_y(0),
				hit_box: row_hit(multi_y(0)),
				doc_url: "https://doc.rust-lang.org/std/sync/struct.LazyLock.html",
				placement: "Static / Scoped · Sync",
				decision_path: path(&[
					d.node_threads,
					d.br_multiple,
					d.node_ownership,
					d.br_unique_scoped,
					NODE_RW,
					BR_ONCE_LAZY,
				]),
				code_example: "use std::sync::LazyLock;\n\nstatic CONFIG: LazyLock<Vec<&str>> = LazyLock::new(|| vec![\"a\", \"b\"]);",
				route_groups: &["containers-group"],
				route_nodes: &["threads", "multi-ownership", "multi-unique-rw"],
				route_edges: &["threads-multiple", "multi-own-unique", "multi-uniq-oncelock"],
				route_footnotes: &["fn-4"],
			},
			ContainerCandidate {
				id: "atomic",
				signature: "Atomic*",
				tokens: TOK_ATOMIC,
				companion: None,
				footnote: Some("(†2)"),
				x: cx_row,
				cy: multi_y(1),
				hit_box: row_hit(multi_y(1)),
				doc_url: "https://doc.rust-lang.org/std/sync/atomic/index.html",
				placement: "Static / Scoped · Lock-free Sync",
				decision_path: path(&[
					d.node_threads,
					d.br_multiple,
					d.node_ownership,
					d.br_unique_scoped,
					NODE_RW,
					BR_ATOMIC_PRIMS,
				]),
				code_example: "use std::sync::atomic::{AtomicUsize, Ordering};\n\nstatic REQS: AtomicUsize = AtomicUsize::new(0);\nREQS.fetch_add(1, Ordering::Relaxed);",
				route_groups: &["containers-group"],
				route_nodes: &["threads", "multi-ownership", "multi-unique-rw"],
				route_edges: &["threads-multiple", "multi-own-unique", "multi-uniq-atomic"],
				route_footnotes: &["fn-2", "fn-4"],
			},
			ContainerCandidate {
				id: "mutex",
				signature: "Mutex<T>",
				tokens: TOK_MUTEX,
				companion: None,
				footnote: Some("(†4)"),
				x: cx_row,
				cy: multi_y(2),
				hit_box: row_hit(multi_y(2)),
				doc_url: "https://doc.rust-lang.org/std/sync/struct.Mutex.html",
				placement: "Static / Scoped · Blocking Lock",
				decision_path: path(&[
					d.node_threads,
					d.br_multiple,
					d.node_ownership,
					d.br_unique_scoped,
					NODE_RW,
					BR_EXCLUSIVE_RW,
				]),
				code_example: "use std::{sync::Mutex, thread};\n\nlet m = Mutex::new(0);\nthread::scope(|s| { s.spawn(|| *m.lock().unwrap() += 1); });",
				route_groups: &["containers-group"],
				route_nodes: &["threads", "multi-ownership", "multi-unique-rw"],
				route_edges: &["threads-multiple", "multi-own-unique", "multi-uniq-mutex"],
				route_footnotes: &["fn-4"],
			},
			ContainerCandidate {
				id: "rwlock",
				signature: "RwLock<T>",
				tokens: TOK_RWLOCK,
				companion: None,
				footnote: Some("(†4)"),
				x: cx_row,
				cy: multi_y(3),
				hit_box: row_hit(multi_y(3)),
				doc_url: "https://doc.rust-lang.org/std/sync/struct.RwLock.html",
				placement: "Static / Scoped · Readers-Writer",
				decision_path: path(&[
					d.node_threads,
					d.br_multiple,
					d.node_ownership,
					d.br_unique_scoped,
					NODE_RW,
					BR_READERS_WRITER,
				]),
				code_example: "use std::sync::RwLock;\n\nstatic TABLE: RwLock<Vec<i32>> = RwLock::new(Vec::new());",
				route_groups: &["containers-group"],
				route_nodes: &["threads", "multi-ownership", "multi-unique-rw"],
				route_edges: &["threads-multiple", "multi-own-unique", "multi-uniq-rwlock"],
				route_footnotes: &["fn-4"],
			},
			ContainerCandidate {
				id: "arc",
				signature: "Arc<T>",
				tokens: TOK_ARC,
				companion: Some("(+ sync::Weak<T>)"),
				footnote: Some("(†3)"),
				x: cx_row,
				cy: multi_y(4),
				hit_box: row_hit(multi_y(4)),
				doc_url: "https://doc.rust-lang.org/std/sync/struct.Arc.html",
				placement: "Heap · Send + Sync (where T: Send+Sync)",
				decision_path: path(&[
					d.node_threads,
					d.br_multiple,
					d.node_ownership,
					d.br_shared,
					d.node_mutable,
					d.br_immutable,
				]),
				code_example: "use std::{sync::Arc, thread};\n\nlet data = Arc::new([1, 2, 3]);\nlet c = Arc::clone(&data);\nthread::spawn(move || assert_eq!(c[0], 1)).join().unwrap();",
				route_groups: &["containers-group"],
				route_nodes: &["threads", "multi-ownership", "multi-shared-mutable"],
				route_edges: &["threads-multiple", "multi-own-shared", "multi-shared-immut"],
				route_footnotes: &["fn-3"],
			},
			ContainerCandidate {
				id: "arc-atomic",
				signature: "Arc<Atomic*>",
				tokens: TOK_ARC_ATOMIC,
				companion: None,
				footnote: Some("(†2)"),
				x: cx_row,
				cy: multi_y(5),
				hit_box: row_hit(multi_y(5)),
				doc_url: "https://doc.rust-lang.org/std/sync/atomic/struct.AtomicBool.html",
				placement: "Heap · Shared Lock-free Flag/Counter",
				decision_path: path(&[
					d.node_threads,
					d.br_multiple,
					d.node_ownership,
					d.br_shared,
					d.node_mutable,
					BR_MUT,
					NODE_RW,
					BR_ATOMIC_PRIMS,
				]),
				code_example: "use std::sync::{Arc, atomic::{AtomicBool, Ordering}};\n\nlet stop = Arc::new(AtomicBool::new(false));\nstop.store(true, Ordering::Release);",
				route_groups: &["containers-group"],
				route_nodes: &["threads", "multi-ownership", "multi-shared-mutable", "multi-shared-rw"],
				route_edges: &["threads-multiple", "multi-own-shared", "multi-shared-mut", "multi-shared-atomic"],
				route_footnotes: &["fn-2"],
			},
			ContainerCandidate {
				id: "arc-mutex",
				signature: "Arc<Mutex<T>>",
				tokens: TOK_ARC_MUTEX,
				companion: None,
				footnote: None,
				x: cx_row,
				cy: multi_y(6),
				hit_box: row_hit(multi_y(6)),
				doc_url: "https://doc.rust-lang.org/std/sync/struct.Mutex.html",
				placement: "Heap · Shared Exclusive Lock",
				decision_path: path(&[
					d.node_threads,
					d.br_multiple,
					d.node_ownership,
					d.br_shared,
					d.node_mutable,
					BR_MUT,
					NODE_RW,
					BR_EXCLUSIVE_RW,
				]),
				code_example: "use std::sync::{Arc, Mutex};\n\nlet shared = Arc::new(Mutex::new(Vec::new()));\nshared.lock().unwrap().push(42);",
				route_groups: &["containers-group"],
				route_nodes: &["threads", "multi-ownership", "multi-shared-mutable", "multi-shared-rw"],
				route_edges: &["threads-multiple", "multi-own-shared", "multi-shared-mut", "multi-shared-mutex"],
				route_footnotes: &[],
			},
			ContainerCandidate {
				id: "arc-rwlock",
				signature: "Arc<RwLock<T>>",
				tokens: TOK_ARC_RWLOCK,
				companion: None,
				footnote: None,
				x: cx_row,
				cy: multi_y(7),
				hit_box: row_hit(multi_y(7)),
				doc_url: "https://doc.rust-lang.org/std/sync/struct.RwLock.html",
				placement: "Heap · Shared Readers-Writer Lock",
				decision_path: path(&[
					d.node_threads,
					d.br_multiple,
					d.node_ownership,
					d.br_shared,
					d.node_mutable,
					BR_MUT,
					NODE_RW,
					BR_READERS_WRITER,
				]),
				code_example: "use std::sync::{Arc, RwLock};\n\nlet cache = Arc::new(RwLock::new(String::from(\"v1\")));\nassert_eq!(&*cache.read().unwrap(), \"v1\");",
				route_groups: &["containers-group"],
				route_nodes: &["threads", "multi-ownership", "multi-shared-mutable", "multi-shared-rw"],
				route_edges: &["threads-multiple", "multi-own-shared", "multi-shared-mut", "multi-shared-rwlock"],
				route_footnotes: &[],
			},
		];

		Self {
			lang,
			theme,
			title: "Rust Memory Container Cheat-sheet",
			subtitle: d.subtitle,
			svg_title: d.svg_title,
			svg_desc: d.svg_desc,
			version_badge: "Rust 1.100.1  ·  USAGI.NETWORK",
			footer_left: "Rust 1.100.1 Edition  ·  MIT License  ·  USAGI.NETWORK",
			footer_right: "https://github.com/usagi/rust-memory-container-cs",
			groups,
			footnotes,
			nodes,
			edges,
			containers,
			thread_divider: (1492.0, 644.0, 1872.0),
		}
	}
}
