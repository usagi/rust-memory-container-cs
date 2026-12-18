//! Ultra-lightweight lazy-loaded WebAssembly exporter for `Rust Memory Container Cheat-sheet`.
//!
//! Loaded on demand only when the user initiates an export (`UNArtDesign 1.1` §3.4).

use rmccs_core::{DiagramScene, Lang, ThemeId, encode_pptx, render_interactive_svg, render_standalone_svg, validate_raster_dimensions};
use wasm_bindgen::prelude::*;

fn resolve_inputs(lang_code: &str, theme_id: &str) -> Result<(Lang, ThemeId), JsValue> {
	let lang = Lang::parse(lang_code).ok_or_else(|| JsValue::from_str(&format!("unsupported language `{lang_code}`")))?;
	let theme = ThemeId::parse(theme_id).ok_or_else(|| JsValue::from_str(&format!("unsupported theme `{theme_id}`")))?;
	Ok((lang, theme))
}

/// Validates target raster dimensions `(width, height)` using checked 64-bit integer arithmetic
/// and returns estimated peak buffer bytes as `f64` (`UNArtDesign 1.1` §3.3).
///
/// # Errors
///
/// Returns a `JsValue` string error if `(width, height)` is zero, overflows, or exceeds safe memory limits.
#[wasm_bindgen]
#[allow(clippy::cast_precision_loss)]
pub fn validate_raster_export(width: u32, height: u32) -> Result<f64, JsValue> {
	validate_raster_dimensions(width, height)
		.map(|bytes| bytes as f64)
		.map_err(|msg| JsValue::from_str(&msg))
}

/// Generates a 100% self-contained standalone `.svg` string at `(width, height)` with isotropic
/// letterboxing for non-16:9 aspect ratios.
///
/// # Errors
///
/// Returns a `JsValue` string error if `lang_code`, `theme_id`, or dimensions (`0`) are invalid.
#[wasm_bindgen]
pub fn export_standalone_svg(lang_code: &str, theme_id: &str, width: u32, height: u32) -> Result<String, JsValue> {
	if width == 0 || height == 0 {
		return Err(JsValue::from_str("width and height must be >= 1"));
	}
	let (lang, theme) = resolve_inputs(lang_code, theme_id)?;
	let scene = DiagramScene::build(lang, theme);
	Ok(render_standalone_svg(&scene, width, height))
}

/// Generates an inline interactive `<svg>` string for `(lang_code, theme_id)`.
///
/// # Errors
///
/// Returns a `JsValue` string error if `lang_code` or `theme_id` is invalid.
#[wasm_bindgen]
pub fn render_preview_svg(lang_code: &str, theme_id: &str) -> Result<String, JsValue> {
	let (lang, theme) = resolve_inputs(lang_code, theme_id)?;
	let scene = DiagramScene::build(lang, theme);
	Ok(render_interactive_svg(&scene))
}

/// Generates a complete, editable 16:9 Widescreen `PowerPoint` `.pptx` file (`Vec<u8>`) directly from
/// the vector [`DiagramScene`].
///
/// # Errors
///
/// Returns a `JsValue` string error if `lang_code` or `theme_id` is invalid.
#[wasm_bindgen]
pub fn export_pptx_bytes(lang_code: &str, theme_id: &str) -> Result<Vec<u8>, JsValue> {
	let (lang, theme) = resolve_inputs(lang_code, theme_id)?;
	let scene = DiagramScene::build(lang, theme);
	Ok(encode_pptx(&scene))
}
