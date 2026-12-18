//! Color themes (`UNArtDesign 1.1` 金環蝕 Dark & 白夜 Light + heritage `The First` Dark & Light)
//! and WCAG 2.1 relative-luminance contrast verification.
//!
//! `UNArtDesign 1.1` reference palette SHA-256: `bd142200794ddc894d48a19a326174baa863c434e5e7467792c28958137d344f`.

/// Canonical diagram & unified UI theme identifiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ThemeId {
	/// 金環蝕 (`annular-eclipse`) — `UNArtDesign 1.1` Dark palette (`#0b1020` surface).
	AnnularEclipse,
	/// 白夜 (`midnight-sun`) — `UNArtDesign 1.1` Light palette (`#fff5e4` surface).
	MidnightSun,
	/// `The First (Dark)` (`the-first-dark`) — Original 2020 `.pptx` / `dark-back` heritage palette (`#0d0d0d` surface).
	TheFirstDark,
	/// `The First (Light)` (`the-first-light`) — Original 2020 `light-back` heritage palette (`#f2f2f2` surface).
	TheFirstLight,
}

impl ThemeId {
	/// All 4 supported color themes.
	pub const ALL: [Self; 4] = [Self::AnnularEclipse, Self::MidnightSun, Self::TheFirstDark, Self::TheFirstLight];

	/// Canonical string identifier used in `data-un-theme`, `localStorage`, and WASM APIs.
	#[must_use]
	pub const fn as_str(self) -> &'static str {
		match self {
			Self::AnnularEclipse => "annular-eclipse",
			Self::MidnightSun => "midnight-sun",
			Self::TheFirstDark => "the-first-dark",
			Self::TheFirstLight => "the-first-light",
		}
	}

	/// Short filename slug (`"dark"`, `"light"`, `"the-first-dark"`, `"the-first-light"`).
	#[must_use]
	pub const fn file_slug(self) -> &'static str {
		match self {
			Self::AnnularEclipse => "dark",
			Self::MidnightSun => "light",
			Self::TheFirstDark => "the-first-dark",
			Self::TheFirstLight => "the-first-light",
		}
	}

	/// Parses a theme identifier or short slug.
	#[must_use]
	pub fn parse(raw: &str) -> Option<Self> {
		match raw.trim() {
			"annular-eclipse" | "dark" => Some(Self::AnnularEclipse),
			"midnight-sun" | "light" => Some(Self::MidnightSun),
			"the-first-dark" | "first-dark" => Some(Self::TheFirstDark),
			"the-first-light" | "first-light" => Some(Self::TheFirstLight),
			_ => None,
		}
	}

	/// Resolves the full [`ThemePalette`] for this theme.
	#[must_use]
	pub const fn palette(self) -> ThemePalette {
		match self {
			Self::AnnularEclipse => ANNULAR_ECLIPSE,
			Self::MidnightSun => MIDNIGHT_SUN,
			Self::TheFirstDark => THE_FIRST_DARK,
			Self::TheFirstLight => THE_FIRST_LIGHT,
		}
	}
}

/// Semantic color category for diagram nodes, edges, and container syntax tokens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SemanticRole {
	/// Primary foreground text (`--un-text`).
	Text,
	/// Secondary/caption foreground text (`--un-secondary`).
	Secondary,
	/// Structural rule / divider (`--un-boundary`).
	Boundary,
	/// Thread cardinality (`green`: `Threads`, `<single>`, `<multiple>`, `Mutex`/`RwLock` inner accent).
	Thread,
	/// Ownership & memory allocation (`orange`: `Ownership`, `Allocate`, `<unique>`, `<shared>`, `<stack>`, `<heap>`).
	Ownership,
	/// Mutability & interior mutability (`amber`: `Mutable`, `Interior-mut`, `<mut>`, `Atomic*` accent).
	Mutability,
	/// Type / initialization constraint (`blue`: `Type / Init`, `<Copy | move>`, `<once | lazy>`).
	TypeCond,
	/// Synchronization / reader-writer access (`crimson`: `R/W`, `<readers/writer>` — does NOT mean error).
	Access,
	/// Container wrapper type name (`teal/cyan`: `Box`, `Cell`, `RefCell`, `Rc`, `Arc`, `Cow`, `Once*`, `Lazy*`).
	Container,
}

impl SemanticRole {
	/// Canonical machine token used for `data-role` print styling hooks.
	#[must_use]
	pub const fn as_str(self) -> &'static str {
		match self {
			Self::Text => "text",
			Self::Secondary => "secondary",
			Self::Boundary => "boundary",
			Self::Thread => "thread",
			Self::Ownership => "ownership",
			Self::Mutability => "mutability",
			Self::TypeCond => "type",
			Self::Access => "access",
			Self::Container => "container",
		}
	}
}

/// Full UI + diagram semantic color tokens (`#RRGGBB` hex).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThemePalette {
	/// Theme identifier.
	pub id: ThemeId,
	/// Display name.
	pub display_name: &'static str,
	/// Background surface.
	pub surface: &'static str,
	/// Slightly elevated panel/node fill.
	pub node_fill: &'static str,
	/// Primary text.
	pub text: &'static str,
	/// Secondary text.
	pub secondary: &'static str,
	/// Structural boundary.
	pub boundary: &'static str,
	/// Primary interactive fill.
	pub primary: &'static str,
	/// Foreground on primary fill.
	pub on_primary: &'static str,
	/// Independent keyboard focus ring.
	pub focus: &'static str,
	/// Header star / brand accent.
	pub header_star: &'static str,
	/// Thread cardinality color.
	pub thread: &'static str,
	/// Ownership & allocation color.
	pub ownership: &'static str,
	/// Mutability color.
	pub mutability: &'static str,
	/// Type / initialization constraint color.
	pub type_cond: &'static str,
	/// Concurrent R/W access color.
	pub access: &'static str,
	/// Container wrapper color.
	pub container: &'static str,
}

impl ThemePalette {
	/// Looks up the hex color string (`"#rrggbb"`) for a [`SemanticRole`].
	#[must_use]
	pub const fn color(self, role: SemanticRole) -> &'static str {
		match role {
			SemanticRole::Text => self.text,
			SemanticRole::Secondary => self.secondary,
			SemanticRole::Boundary => self.boundary,
			SemanticRole::Thread => self.thread,
			SemanticRole::Ownership => self.ownership,
			SemanticRole::Mutability => self.mutability,
			SemanticRole::TypeCond => self.type_cond,
			SemanticRole::Access => self.access,
			SemanticRole::Container => self.container,
		}
	}

	/// Returns the `RRGGBB` 6-character uppercase hex without `#` (used by `DrawingML` `.pptx` XML).
	#[must_use]
	pub fn hex6_upper(hex: &str) -> String {
		hex.trim_start_matches('#').to_ascii_uppercase()
	}
}

/// 金環蝕 (`annular-eclipse`) Dark palette from `palette.json` (`UNArtDesign 1.1`).
pub const ANNULAR_ECLIPSE: ThemePalette = ThemePalette {
	id: ThemeId::AnnularEclipse,
	display_name: "金環蝕 / Annular Eclipse",
	surface: "#0b1020",
	node_fill: "#10172c",
	text: "#fff6e7",
	secondary: "#c1c5db",
	boundary: "#8994b5",
	primary: "#ffcf39",
	on_primary: "#0b1020",
	focus: "#c5acff",
	header_star: "#ffcf39",
	thread: "#acdf86",
	ownership: "#f3ad72",
	mutability: "#ffcf39",
	type_cond: "#8ebdff",
	access: "#ff909f",
	container: "#69dfed",
};

/// 白夜 (`midnight-sun`) Light palette from `palette.json` (`UNArtDesign 1.1`).
/// Note: Per `UNArtDesign 1.1` §1, `gold` (`#ffd339`) is never used for small text or critical lines.
pub const MIDNIGHT_SUN: ThemePalette = ThemePalette {
	id: ThemeId::MidnightSun,
	display_name: "白夜 / Midnight Sun",
	surface: "#fff5e4",
	node_fill: "#f8ecd7",
	text: "#161b33",
	secondary: "#53506a",
	boundary: "#877391",
	primary: "#161b33",
	on_primary: "#fff5e4",
	focus: "#684491",
	header_star: "#161b33",
	thread: "#306120",
	ownership: "#864308",
	mutability: "#745100",
	type_cond: "#244f9a",
	access: "#a52645",
	container: "#00606d",
};

/// `The First (Dark)` — Authentic 2020 original `rust-memory-container-cs.pptx` (`dark-back`) palette.
/// Extracted directly from original `ppt/theme/theme1.xml` & `ppt/slides/slide1.xml` (`#0d0d0d`, `#70ad47`, `#ed7d31`, `#ffc000`, `#5b9bd5`, `#00b0f0`).
pub const THE_FIRST_DARK: ThemePalette = ThemePalette {
	id: ThemeId::TheFirstDark,
	display_name: "The First (Dark)",
	surface: "#0d0d0d",
	node_fill: "#121212",
	text: "#ffffff",
	secondary: "#9e9e9e",
	boundary: "#6e6e6e",
	primary: "#ffc000",
	on_primary: "#0d0d0d",
	focus: "#5b9bd5",
	header_star: "#ffc000",
	thread: "#70ad47",
	ownership: "#ed7d31",
	mutability: "#ffc000",
	type_cond: "#5b9bd5",
	access: "#f04444",
	container: "#00b0f0",
};

/// `The First (Light)` — Heritage 2020 `light-back` (`#f2f2f2` surface + hue-preserved light-surface original accents).
pub const THE_FIRST_LIGHT: ThemePalette = ThemePalette {
	id: ThemeId::TheFirstLight,
	display_name: "The First (Light)",
	surface: "#f2f2f2",
	node_fill: "#ffffff",
	text: "#111111",
	secondary: "#525252",
	boundary: "#737373",
	primary: "#1a1a1a",
	on_primary: "#ffffff",
	focus: "#1d56a8",
	header_star: "#993f00",
	thread: "#2b6812",
	ownership: "#993f00",
	mutability: "#7d5200",
	type_cond: "#1d4f96",
	access: "#b00000",
	container: "#005a82",
};

/// Parses a `#RRGGBB` hex string into `(r, g, b)` bytes.
#[must_use]
pub fn parse_hex_rgb(hex: &str) -> Option<(u8, u8, u8)> {
	let clean = hex.strip_prefix('#').unwrap_or(hex);
	if clean.len() != 6 {
		return None;
	}
	let r = u8::from_str_radix(&clean[0..2], 16).ok()?;
	let g = u8::from_str_radix(&clean[2..4], 16).ok()?;
	let b = u8::from_str_radix(&clean[4..6], 16).ok()?;
	Some((r, g, b))
}

/// Computes WCAG 2.1 relative luminance in `0.0..=1.0`.
#[must_use]
pub fn relative_luminance(r: u8, g: u8, b: u8) -> f64 {
	let chan = |c: u8| {
		let s = f64::from(c) / 255.0;
		if s <= 0.04045 { s / 12.92 } else { ((s + 0.055) / 1.055).powf(2.4) }
	};
	0.2126_f64.mul_add(chan(r), 0.7152_f64.mul_add(chan(g), 0.0722 * chan(b)))
}

/// Computes WCAG 2.1 contrast ratio (`1.0..=21.0`) between two `#RRGGBB` colors.
#[must_use]
pub fn contrast_ratio_hex(fg_hex: &str, bg_hex: &str) -> Option<f64> {
	let (fr, fg, fb) = parse_hex_rgb(fg_hex)?;
	let (br, bg, bb) = parse_hex_rgb(bg_hex)?;
	let l1 = relative_luminance(fr, fg, fb);
	let l2 = relative_luminance(br, bg, bb);
	let (bright, dark) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
	Some((bright + 0.05) / (dark + 0.05))
}
