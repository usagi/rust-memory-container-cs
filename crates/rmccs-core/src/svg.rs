//! Pure-Rust self-contained vector SVG generator (`UNArtDesign 1.1` §2 & §3).
//!
//! Guarantees:
//! - Explicit `width`, `height`, and isotropic letterboxed `viewBox` (never stretches on non-16:9 sizes).
//! - Explicit `<polygon>` arrowheads and inline hex colors — zero `<script>`, zero external URLs, zero host CSS reliance.
//! - Monospace font stack for Rust types/operators; high-legibility sans-serif stack for prose/decisions.
//! - Full XML escaping on all text and attribute strings, plus `<title>` and `<desc>` accessibility elements.

use std::fmt::Write as _;

use crate::scene::{CANVAS_HEIGHT, CANVAS_WIDTH, DiagramScene};

const FONT_MONO: &str = "ui-monospace,'Cascadia Code','JetBrains Mono','SFMono-Regular',Consolas,'Liberation Mono',Menlo,monospace";
const FONT_SANS: &str = "system-ui,-apple-system,'Segoe UI','Hiragino Sans','Noto Sans JP','Noto Sans SC','Noto Sans TC','Malgun Gothic','DejaVu Sans',sans-serif";
const PROJECT_MIT_LICENSE: &str = include_str!("../../../LICENSE");

/// Escapes XML special characters (`&`, `<`, `>`, `"`, `'`).
#[must_use]
pub fn xml_escape(raw: &str) -> String {
	let mut out = String::with_capacity(raw.len() + 8);
	for ch in raw.chars() {
		match ch {
			'&' => out.push_str("&amp;"),
			'<' => out.push_str("&lt;"),
			'>' => out.push_str("&gt;"),
			'"' => out.push_str("&quot;"),
			'\'' => out.push_str("&apos;"),
			_ => out.push(ch),
		}
	}
	out
}

/// Computes an isotropic `viewBox` `(vb_x, vb_y, vb_w, vb_h)` that centers the `1920 × 1080` canvas inside
/// `(out_width, out_height)` without stretching, filling any extra margin with the theme's surface color.
#[must_use]
pub fn compute_letterbox_viewbox(out_width: u32, out_height: u32) -> (f64, f64, f64, f64) {
	let w = f64::from(out_width.max(1));
	let h = f64::from(out_height.max(1));
	let target_ratio = w / h;
	let canonical_ratio = CANVAS_WIDTH / CANVAS_HEIGHT;

	if (target_ratio - canonical_ratio).abs() <= 1e-6 {
		(0.0, 0.0, CANVAS_WIDTH, CANVAS_HEIGHT)
	} else if target_ratio > canonical_ratio {
		// Wider than 16:9 (pillarbox margins on left & right)
		let vb_h = CANVAS_HEIGHT;
		let vb_w = CANVAS_HEIGHT * target_ratio;
		let vb_x = -0.5 * (vb_w - CANVAS_WIDTH);
		(vb_x, 0.0, vb_w, vb_h)
	} else {
		// Taller than 16:9 (letterbox margins on top & bottom)
		let vb_w = CANVAS_WIDTH;
		let vb_h = CANVAS_WIDTH / target_ratio;
		let vb_y = -0.5 * (vb_h - CANVAS_HEIGHT);
		(0.0, vb_y, vb_w, vb_h)
	}
}

/// Renders a 100% self-contained standalone `.svg` string for `scene` at `(out_width, out_height)`.
#[must_use]
pub fn render_standalone_svg(scene: &DiagramScene, out_width: u32, out_height: u32) -> String {
	render_svg_internal(scene, out_width, out_height, false)
}

/// Renders an interactive inline `<svg>` string (adding keyboard `tabindex="0"` and `role="button"` on
/// container rows for the Web UI inspector while remaining free of inline scripts).
#[must_use]
pub fn render_interactive_svg(scene: &DiagramScene) -> String {
	render_svg_internal(scene, 1920, 1080, true)
}

#[allow(clippy::too_many_lines)]
fn render_svg_internal(scene: &DiagramScene, out_width: u32, out_height: u32, interactive: bool) -> String {
	let pal = scene.theme.palette();
	let (vb_x, vb_y, vb_w, vb_h) = compute_letterbox_viewbox(out_width, out_height);

	let mut svg = String::with_capacity(28_672);
	if !interactive {
		svg.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
	}
	let _ = writeln!(
		svg,
		"<svg xmlns=\"http://www.w3.org/2000/svg\" xml:lang=\"{lang}\" width=\"{out_width}\" height=\"{out_height}\" viewBox=\"{vb_x:.2} {vb_y:.2} {vb_w:.2} {vb_h:.2}\" role=\"img\" aria-labelledby=\"rmccs-svg-title rmccs-svg-desc\">",
		lang = scene.lang.code(),
	);
	let _ = writeln!(svg, "  <title id=\"rmccs-svg-title\">{}</title>", xml_escape(scene.svg_title));
	let _ = writeln!(svg, "  <desc id=\"rmccs-svg-desc\">{}</desc>", xml_escape(scene.svg_desc));
	if !interactive {
		let _ = writeln!(
			svg,
			"  <metadata id=\"rmccs-svg-license\">{}</metadata>",
			xml_escape(PROJECT_MIT_LICENSE.trim())
		);
	}

	// Full-bleed background surface (covers any letterbox/pillarbox margins cleanly; overridden to paper-white in @media print)
	let bg_cls = if interactive { " class=\"rmccs-bg\"" } else { "" };
	let _ = writeln!(
		svg,
		"  <rect{bg_cls} x=\"{vb_x:.2}\" y=\"{vb_y:.2}\" width=\"{vb_w:.2}\" height=\"{vb_h:.2}\" fill=\"{}\"/>",
		pal.surface
	);

	// 1. Top Header Band: Small 4-pointed star `✦` + Title + Localized Subtitle + Version + 1px Rule
	let _ = writeln!(svg, "  <g id=\"header\">");
	let _ = writeln!(
		svg,
		"    <text x=\"36\" y=\"48\" font-family=\"{FONT_SANS}\" font-size=\"22\" font-weight=\"700\" fill=\"{}\">✦</text>",
		pal.header_star
	);
	let _ = writeln!(
		svg,
		"    <text x=\"68\" y=\"49\" font-family=\"{FONT_SANS}\" font-size=\"27\" font-weight=\"700\" fill=\"{}\">{}</text>",
		pal.text,
		xml_escape(scene.title)
	);
	let _ = writeln!(
		svg,
		"    <text x=\"570\" y=\"48\" font-family=\"{FONT_SANS}\" font-size=\"15.5\" font-weight=\"500\" fill=\"{}\">{}</text>",
		pal.secondary,
		xml_escape(scene.subtitle)
	);
	let _ = writeln!(
		svg,
		"    <text x=\"1884\" y=\"48\" text-anchor=\"end\" font-family=\"{FONT_MONO}\" font-size=\"14.5\" font-weight=\"600\" fill=\"{}\">{}</text>",
		pal.secondary,
		xml_escape(scene.version_badge)
	);
	let _ = writeln!(
		svg,
		"    <line x1=\"36\" y1=\"68\" x2=\"1884\" y2=\"68\" stroke=\"{}\" stroke-width=\"1\" stroke-opacity=\"0.55\"/>",
		pal.boundary
	);
	svg.push_str("  </g>\n");

	// 2. Footnotes Grid (2x2) — enlarged to 14.6px for clear legibility even at 1280x720 / laptop scale
	svg.push_str("  <g id=\"footnotes\">\n");
	for fn_block in &scene.footnotes {
		let fn_cls = if interactive { " class=\"rmccs-fn\"" } else { "" };
		let _ = writeln!(
			svg,
			"    <text id=\"{}\"{fn_cls} x=\"{:.1}\" y=\"{:.1}\" font-family=\"{FONT_SANS}\" font-size=\"14.6\" fill=\"{}\">",
			fn_block.id,
			fn_block.x,
			fn_block.y + 17.5,
			pal.secondary
		);
		let _ = writeln!(
			svg,
			"      <tspan x=\"{:.1}\" dy=\"0\">{}</tspan>",
			fn_block.x,
			xml_escape(fn_block.lines[0])
		);
		let _ = writeln!(
			svg,
			"      <tspan x=\"{:.1}\" dy=\"21.5\">{}</tspan>",
			fn_block.x + 26.0,
			xml_escape(fn_block.lines[1])
		);
		svg.push_str("    </text>\n");
	}
	svg.push_str("  </g>\n");

	// 3. Dashed Grouping Frames (Top-Right References/CoW & Right-Hand Candidate Column)
	svg.push_str("  <g id=\"groups\">\n");
	for grp in &scene.groups {
		let stroke = pal.color(grp.role);
		if interactive {
			let _ = writeln!(
				svg,
				"    <g id=\"grp-{}\" class=\"rmccs-group\" data-role=\"{}\">",
				grp.id,
				grp.role.as_str()
			);
		} else {
			let _ = writeln!(svg, "    <g id=\"grp-{}\">", grp.id);
		}
		let _ = writeln!(
			svg,
			"      <rect id=\"{}\" x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"4\" fill=\"none\" stroke=\"{stroke}\" stroke-width=\"1.5\" stroke-dasharray=\"7 5\" stroke-opacity=\"0.85\"/>",
			grp.id, grp.x, grp.y, grp.w, grp.h
		);
		if let Some(cap) = grp.caption {
			let _ = writeln!(
				svg,
				"      <text x=\"{:.1}\" y=\"{:.1}\" font-family=\"{FONT_SANS}\" font-size=\"13\" font-weight=\"600\" fill=\"{}\">{}</text>",
				grp.x + 14.0,
				grp.y + 20.0,
				pal.secondary,
				xml_escape(cap)
			);
		}
		svg.push_str("    </g>\n");
	}
	// Subtle divider inside container column between Single-Thread and Multi-Thread rows
	let (dx1, dy, dx2) = scene.thread_divider;
	let _ = writeln!(
		svg,
		"    <line x1=\"{dx1:.1}\" y1=\"{dy:.1}\" x2=\"{dx2:.1}\" y2=\"{dy:.1}\" stroke=\"{}\" stroke-width=\"1\" stroke-dasharray=\"3 5\" stroke-opacity=\"0.45\"/>",
		pal.boundary
	);
	svg.push_str("  </g>\n");

	// 4. Directed Edges (Orthogonal Polylines + Self-Contained Triangular Arrowheads + Labels)
	svg.push_str("  <g id=\"edges\">\n");
	for edge in &scene.edges {
		if interactive {
			let _ = writeln!(
				svg,
				"    <g id=\"edge-{}\" class=\"rmccs-edge\" data-role=\"{}\">",
				edge.id,
				edge.role.as_str()
			);
		} else {
			let _ = writeln!(svg, "    <g id=\"edge-{}\">", edge.id);
		}
		let color = pal.color(edge.role);
		if edge.points.len() >= 2 {
			let last_idx = edge.points.len() - 1;
			let (px, py) = edge.points[last_idx - 1];
			let (tx, ty) = edge.points[last_idx];
			let dx = tx - px;
			let dy = ty - py;
			let seg_len = dx.hypot(dy);
			let (ux, uy) = if seg_len > 1e-6 { (dx / seg_len, dy / seg_len) } else { (1.0, 0.0) };

			// Shorten line end by 7px so stroke cleanly meets the base of the 9px arrowhead
			let shorten = 7.0_f64.min(seg_len * 0.5);
			let end_x = tx - ux * shorten;
			let end_y = ty - uy * shorten;

			let mut d_attr = String::with_capacity(64);
			for (i, &(vx, vy)) in edge.points.iter().enumerate() {
				let (fx, fy) = if i == last_idx { (end_x, end_y) } else { (vx, vy) };
				if i == 0 {
					let _ = write!(d_attr, "M{fx:.1} {fy:.1}");
				} else {
					let _ = write!(d_attr, " L{fx:.1} {fy:.1}");
				}
			}

			let dash_attr = if edge.dashed { " stroke-dasharray=\"5 4\"" } else { "" };
			if interactive {
				let _ = writeln!(
					svg,
					"      <path class=\"rmccs-edge-hit\" d=\"{d_attr}\" fill=\"none\" stroke=\"transparent\" stroke-width=\"14\" stroke-linejoin=\"round\"/>"
				);
			}
			let _ = writeln!(
				svg,
				"      <path class=\"rmccs-edge-line\" d=\"{d_attr}\" fill=\"none\" stroke=\"{color}\" stroke-width=\"1.85\" stroke-linejoin=\"round\"{dash_attr}/>"
			);

			// Explicit triangular arrowhead pointing at `(tx, ty)`
			let arrow_len = 9.0;
			let arrow_half_w = 4.4;
			let bx = tx - ux * arrow_len;
			let by = ty - uy * arrow_len;
			let nx = -uy;
			let ny = ux;
			let p1x = bx + nx * arrow_half_w;
			let p1y = by + ny * arrow_half_w;
			let p2x = bx - nx * arrow_half_w;
			let p2y = by - ny * arrow_half_w;
			let _ = writeln!(
				svg,
				"      <polygon points=\"{tx:.1},{ty:.1} {p1x:.1},{p1y:.1} {p2x:.1},{p2y:.1}\" fill=\"{color}\"/>"
			);
		}

		if let Some(lbl) = &edge.label {
			let lbl_color = pal.color(lbl.role);
			let role_attr = if interactive {
				format!(" class=\"rmccs-edge-lbl\" data-role=\"{}\"", lbl.role.as_str())
			} else {
				String::new()
			};
			let _ = write!(
				svg,
				"      <text{role_attr} x=\"{:.1}\" y=\"{:.1}\" font-family=\"{FONT_MONO}\" font-size=\"15\" font-weight=\"600\" fill=\"{lbl_color}\">{}",
				lbl.x,
				lbl.y,
				xml_escape(lbl.text)
			);
			if let Some(fn_mark) = lbl.footnote {
				let _ = write!(
					svg,
					"<tspan class=\"rmccs-fn-ref\" dx=\"4\" dy=\"-5\" font-family=\"{FONT_SANS}\" font-size=\"11.5\" font-weight=\"500\" fill=\"{}\">{}</tspan>",
					pal.secondary,
					xml_escape(fn_mark)
				);
			}
			svg.push_str("</text>\n");
		}
		svg.push_str("    </g>\n");
	}
	svg.push_str("  </g>\n");

	// 5. Decision Node Boxes
	svg.push_str("  <g id=\"nodes\">\n");
	for node in &scene.nodes {
		let border = pal.color(node.role);
		if interactive {
			let _ = writeln!(
				svg,
				"    <g id=\"node-{}\" class=\"rmccs-node\" data-role=\"{}\">",
				node.id,
				node.role.as_str()
			);
		} else {
			let _ = writeln!(svg, "    <g id=\"node-{}\">", node.id);
		}
		let _ = writeln!(
			svg,
			"      <rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"3\" fill=\"{}\" stroke=\"{border}\" stroke-width=\"1.8\"/>",
			node.x, node.y, node.w, node.h, pal.node_fill
		);
		let _ = writeln!(
			svg,
			"      <text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-family=\"{FONT_SANS}\" font-size=\"18\" font-weight=\"600\" fill=\"{}\">{}</text>",
			node.cx(),
			node.cy() + 6.5,
			pal.text,
			xml_escape(node.label)
		);
		svg.push_str("    </g>\n");
	}
	svg.push_str("  </g>\n");

	// 6. Right-Hand & Top-Right Rust Memory Container Candidates
	svg.push_str("  <g id=\"containers\">\n");
	for (idx, cand) in scene.containers.iter().enumerate() {
		let (hx, hy, hw, hh) = cand.hit_box;
		if interactive {
			let tab_idx = if idx == 0 { "0" } else { "-1" };
			let _ = writeln!(
				svg,
				"    <g id=\"cand-{id}\" class=\"rmccs-candidate\" data-container-id=\"{id}\" tabindex=\"{tab_idx}\" role=\"button\" aria-label=\"{sig}\">",
				id = cand.id,
				sig = xml_escape(cand.signature)
			);
			let _ = writeln!(
				svg,
				"      <rect class=\"rmccs-hit\" x=\"{hx:.1}\" y=\"{hy:.1}\" width=\"{hw:.1}\" height=\"{hh:.1}\" rx=\"4\" fill=\"transparent\"/>"
			);
			let _ = writeln!(
				svg,
				"      <line class=\"rmccs-sel-bar\" x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"none\" stroke-width=\"3.5\" stroke-linecap=\"round\"/>",
				hx + 2.0,
				hy + 5.0,
				hx + 2.0,
				hy + hh - 5.0
			);
		} else {
			let _ = writeln!(svg, "    <g id=\"cand-{}\">", cand.id);
		}

		let _ = write!(
			svg,
			"      <text x=\"{:.1}\" y=\"{:.1}\" font-family=\"{FONT_MONO}\" font-size=\"18.5\" font-weight=\"600\">",
			cand.x,
			cand.cy + 6.5
		);
		for tok in cand.tokens {
			if interactive {
				let _ = write!(
					svg,
					"<tspan class=\"rmccs-tok\" data-role=\"{}\" fill=\"{}\">{}</tspan>",
					tok.role.as_str(),
					pal.color(tok.role),
					xml_escape(tok.text)
				);
			} else {
				let _ = write!(svg, "<tspan fill=\"{}\">{}</tspan>", pal.color(tok.role), xml_escape(tok.text));
			}
		}
		if let Some(comp) = cand.companion {
			let comp_cls = if interactive { " class=\"rmccs-comp\"" } else { "" };
			let _ = write!(
				svg,
				"<tspan{comp_cls} dx=\"7\" font-size=\"13.5\" font-weight=\"500\" fill=\"{}\">{}</tspan>",
				pal.secondary,
				xml_escape(comp)
			);
		}
		if let Some(fn_mark) = cand.footnote {
			let fn_cls = if interactive { " class=\"rmccs-fn-ref\"" } else { "" };
			let _ = write!(
				svg,
				"<tspan{fn_cls} dx=\"5\" dy=\"-6\" font-family=\"{FONT_SANS}\" font-size=\"12\" font-weight=\"500\" fill=\"{}\">{}</tspan>",
				pal.secondary,
				xml_escape(fn_mark)
			);
		}
		svg.push_str("</text>\n    </g>\n");
	}
	svg.push_str("  </g>\n");

	// 7. Bottom Footer Metadata
	svg.push_str("  <g id=\"footer\">\n");
	let _ = writeln!(
		svg,
		"    <text x=\"36\" y=\"1054\" font-family=\"{FONT_SANS}\" font-size=\"13\" fill=\"{}\">{}</text>",
		pal.secondary,
		xml_escape(scene.footer_left)
	);
	let _ = writeln!(
		svg,
		"    <text x=\"1884\" y=\"1054\" text-anchor=\"end\" font-family=\"{FONT_MONO}\" font-size=\"13\" fill=\"{}\">{}</text>",
		pal.secondary,
		xml_escape(scene.footer_right)
	);
	svg.push_str("  </g>\n");

	svg.push_str("</svg>\n");
	svg
}
