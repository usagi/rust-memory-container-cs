//! Accessible prose decision-path formatter and zero-dependency JSON metadata serializer for the Web UI.

use std::fmt::Write as _;

use crate::{
	i18n::Lang,
	palette::ThemeId,
	scene::{DiagramScene, RUST_EDITION_VERSION},
};

/// Maximum allowed raster pixel count (`8192 × 8192 = 67,108,864` pixels, ~256 MiB RGBA surface)
/// validated prior to buffer allocation (`UNArtDesign 1.1` §3.3).
pub const MAX_RASTER_PIXELS: u64 = 67_108_864;
/// Maximum single dimension (`16,384` px) accepted by browser `<canvas>` engines without silent clamping.
pub const MAX_RASTER_DIMENSION: u32 = 16_384;

/// Validates `(width, height)` and estimates peak memory bytes (`W × H × 4` canvas + intermediate export buffer)
/// using checked integer arithmetic (`UNArtDesign 1.1` §3.3).
///
/// # Errors
///
/// Returns a descriptive diagnostic message if dimensions are `0`, overflow, or exceed safe raster limits.
pub fn validate_raster_dimensions(width: u32, height: u32) -> Result<u64, String> {
	if width == 0 || height == 0 {
		return Err(String::from("width and height must both be at least 1 px"));
	}
	if width > MAX_RASTER_DIMENSION || height > MAX_RASTER_DIMENSION {
		return Err(format!(
			"requested {width}×{height} exceeds maximum canvas dimension ({MAX_RASTER_DIMENSION} px)"
		));
	}
	let pixels = u64::from(width)
		.checked_mul(u64::from(height))
		.ok_or_else(|| String::from("integer overflow computing pixel count"))?;
	if pixels > MAX_RASTER_PIXELS {
		return Err(format!(
			"requested {width}×{height} ({pixels} px) exceeds safe memory ceiling ({MAX_RASTER_PIXELS} px)"
		));
	}
	// Estimate peak bytes: RGBA canvas surface (4 B/px) + encoded/intermediate headroom (2 B/px) = 6 B/px
	pixels
		.checked_mul(6)
		.ok_or_else(|| String::from("integer overflow estimating raster buffer memory"))
}

/// Renders a Markdown / plain-text accessible decision-path table from `scene` (`UNArtDesign 1.1` §2).
#[must_use]
pub fn render_markdown_decision_table(lang: Lang) -> String {
	let scene = DiagramScene::build(lang, ThemeId::AnnularEclipse);
	let mut out = String::with_capacity(4096);
	let _ = writeln!(out, "| Container | Category | Decision Path | Docs |");
	let _ = writeln!(out, "| :--- | :--- | :--- | :--- |");
	for c in &scene.containers {
		let path_joined = c.decision_path.join(" → ");
		let _ = writeln!(
			out,
			"| `{}` | {} | {} | [std]({}) |",
			c.signature, c.placement, path_joined, c.doc_url
		);
	}
	out
}

fn json_escape(raw: &str) -> String {
	let mut out = String::with_capacity(raw.len() + 8);
	for ch in raw.chars() {
		match ch {
			'"' => out.push_str("\\\""),
			'\\' => out.push_str("\\\\"),
			'\n' => out.push_str("\\n"),
			'\r' => out.push_str("\\r"),
			'\t' => out.push_str("\\t"),
			c if c.is_control() => {
				let _ = write!(out, "\\u{:04x}", c as u32);
			}
			c => out.push(c),
		}
	}
	out
}

fn write_json_str_slice(buf: &mut String, items: &[&str]) {
	buf.push('[');
	for (i, item) in items.iter().enumerate() {
		if i > 0 {
			buf.push(',');
		}
		let _ = write!(buf, "\"{}\"", json_escape(item));
	}
	buf.push(']');
}

/// Builds the static `data.json` bundle consumed by the Web UI on first load.
#[must_use]
pub fn build_web_data_json() -> String {
	let mut j = String::with_capacity(32_768);
	let _ = write!(j, "{{\"version\":\"{}\",\"languages\":[", json_escape(RUST_EDITION_VERSION));
	for (idx, lang) in Lang::ALL.iter().copied().enumerate() {
		if idx > 0 {
			j.push(',');
		}
		let _ = write!(
			j,
			"{{\"code\":\"{}\",\"name\":\"{}\"}}",
			json_escape(lang.code()),
			json_escape(lang.native_name())
		);
	}
	j.push_str("],\"ui\":{");
	for (idx, lang) in Lang::ALL.iter().copied().enumerate() {
		if idx > 0 {
			j.push(',');
		}
		let d = lang.dict();
		let _ = write!(
			j,
			"\"{}\":{{\"subtitle\":\"{}\",\"themeLabel\":\"{}\",\"themeSystem\":\"{}\",\
\"themeAnnular\":\"{}\",\"themeMidnight\":\"{}\",\"langLabel\":\"{}\",\"exportBtn\":\"{}\",\
\"format\":\"{}\",\"resolution\":\"{}\",\"customSize\":\"{}\",\"lockRatio\":\"{}\",\
\"downloadAction\":\"{}\",\"busyAction\":\"{}\",\
\"printHeading\":\"{}\",\"printMono\":\"{}\",\"printColor\":\"{}\",\
\"printHint\":\"{}\",\"printAction\":\"{}\",\
\"referenceToggle\":\"{}\",\"copy\":\"{}\",\"copied\":\"{}\",\"close\":\"{}\"}}",
			json_escape(lang.code()),
			json_escape(d.subtitle),
			json_escape(d.ui_theme_label),
			json_escape(d.ui_theme_system),
			json_escape(d.ui_theme_annular),
			json_escape(d.ui_theme_midnight),
			json_escape(d.ui_lang_label),
			json_escape(d.ui_export_btn),
			json_escape(d.ui_format),
			json_escape(d.ui_resolution),
			json_escape(d.ui_custom_size),
			json_escape(d.ui_lock_ratio),
			json_escape(d.ui_download_action),
			json_escape(d.ui_busy_action),
			json_escape(d.ui_print_heading),
			json_escape(d.ui_print_mono),
			json_escape(d.ui_print_color),
			json_escape(d.ui_print_hint),
			json_escape(d.ui_print_action),
			json_escape(d.ui_reference_toggle),
			json_escape(d.ui_copy),
			json_escape(d.ui_copied),
			json_escape(d.ui_close),
		);
	}

	// Container list (canonical IDs, signatures, docs, code, and per-language decision paths)
	let base_scene = DiagramScene::build(Lang::En, ThemeId::AnnularEclipse);
	j.push_str("},\"containers\":[");
	for (c_idx, cand) in base_scene.containers.iter().enumerate() {
		if c_idx > 0 {
			j.push(',');
		}
		let _ = write!(
			j,
			"{{\"id\":\"{}\",\"signature\":\"{}\",\"companion\":\"{}\",\"footnote\":\"{}\",\
\"placement\":\"{}\",\"docUrl\":\"{}\",\"code\":\"{}\",\"route\":{{\"groups\":",
			json_escape(cand.id),
			json_escape(cand.signature),
			json_escape(cand.companion.unwrap_or("")),
			json_escape(cand.footnote.unwrap_or("")),
			json_escape(cand.placement),
			json_escape(cand.doc_url),
			json_escape(cand.code_example),
		);
		write_json_str_slice(&mut j, cand.route_groups);
		j.push_str(",\"nodes\":");
		write_json_str_slice(&mut j, cand.route_nodes);
		j.push_str(",\"edges\":");
		write_json_str_slice(&mut j, cand.route_edges);
		j.push_str(",\"footnotes\":");
		write_json_str_slice(&mut j, cand.route_footnotes);
		j.push_str("},\"paths\":{");
		for (l_idx, lang) in Lang::ALL.iter().copied().enumerate() {
			if l_idx > 0 {
				j.push(',');
			}
			let l_scene = DiagramScene::build(lang, ThemeId::AnnularEclipse);
			let path_str = l_scene.containers[c_idx].decision_path.join(" → ");
			let _ = write!(j, "\"{}\":\"{}\"", json_escape(lang.code()), json_escape(&path_str));
		}
		j.push_str("}}");
	}
	j.push_str("]}");
	j
}
