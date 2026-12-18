//! Core Rust `1.100.1` Memory Container Cheat-sheet generator (`UNArtDesign 1.1`).

pub mod i18n;
pub mod palette;
pub mod pptx;
pub mod scene;
pub mod svg;
pub mod text;

pub use crate::{
	i18n::{Dict, Lang},
	palette::{ANNULAR_ECLIPSE, MIDNIGHT_SUN, SemanticRole, THE_FIRST_DARK, THE_FIRST_LIGHT, ThemeId, ThemePalette, contrast_ratio_hex},
	pptx::encode_pptx,
	scene::{CANVAS_HEIGHT, CANVAS_WIDTH, ContainerCandidate, DiagramScene, RUST_EDITION_VERSION},
	svg::{compute_letterbox_viewbox, render_interactive_svg, render_standalone_svg, xml_escape},
	text::{MAX_RASTER_DIMENSION, MAX_RASTER_PIXELS, build_web_data_json, render_markdown_decision_table, validate_raster_dimensions},
};

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn wcag_contrast_ratios_exceed_4_5_to_1_across_all_roles_and_themes() {
		let text_roles = [
			SemanticRole::Text,
			SemanticRole::Secondary,
			SemanticRole::Thread,
			SemanticRole::Ownership,
			SemanticRole::Mutability,
			SemanticRole::TypeCond,
			SemanticRole::Access,
			SemanticRole::Container,
		];

		for theme in ThemeId::ALL {
			let pal = theme.palette();
			for role in text_roles {
				let ratio_surface = contrast_ratio_hex(pal.color(role), pal.surface).unwrap();
				assert!(
					ratio_surface >= 4.5,
					"theme {theme:?} role {role:?} ({}) against surface ({}) has contrast {ratio_surface:.2} < 4.5",
					pal.color(role),
					pal.surface
				);
				let ratio_node = contrast_ratio_hex(pal.color(role), pal.node_fill).unwrap();
				assert!(
					ratio_node >= 4.5,
					"theme {theme:?} role {role:?} ({}) against node_fill ({}) has contrast {ratio_node:.2} < 4.5",
					pal.color(role),
					pal.node_fill
				);
			}
			// Primary button foreground/background pair >= 4.5:1
			let btn_ratio = contrast_ratio_hex(pal.on_primary, pal.primary).unwrap();
			assert!(btn_ratio >= 4.5, "primary button contrast {btn_ratio:.2} < 4.5 in {theme:?}");

			// Boundary and focus >= 3.0:1 against surface
			assert!(contrast_ratio_hex(pal.boundary, pal.surface).unwrap() >= 3.0);
			assert!(contrast_ratio_hex(pal.focus, pal.surface).unwrap() >= 3.0);
		}
	}

	#[test]
	fn all_9_languages_preserve_untranslated_rust_tokens_and_have_non_overlapping_nodes() {
		for lang in Lang::ALL {
			let d = lang.dict();
			// Footnotes must retain their markers and core untranslated Rust identifiers
			assert!(d.fn1[0].contains("(†1)") && d.fn1[0].contains("mut"));
			assert!(d.fn2[0].contains("(†2)") && d.fn2[0].contains("Atomic*") && d.fn2[1].contains("Ordering"));
			assert!(d.fn3[0].contains("(†3)") && d.fn3[0].contains("Cell<T>") && d.fn3[0].contains("RefCell<T>"));
			assert!(d.fn4[0].contains("(†4)") && d.fn4[0].contains("static") && d.fn4[1].contains("OnceCell"));

			for theme in ThemeId::ALL {
				let scene = DiagramScene::build(lang, theme);
				assert_eq!(scene.containers.len(), 20);

				// Verify zero decision-node bounding-box overlaps
				for i in 0..scene.nodes.len() {
					for j in (i + 1)..scene.nodes.len() {
						let a = &scene.nodes[i];
						let b = &scene.nodes[j];
						let separated =
							a.right() + 8.0 <= b.x || b.right() + 8.0 <= a.x || a.bottom() + 8.0 <= b.y || b.bottom() + 8.0 <= a.y;
						assert!(separated, "nodes `{}` and `{}` overlap in {:?}", a.id, b.id, lang);
					}
				}

				// Verify every footnote line at 14.6px respects column horizontal margins before Col 2 (682) & Ref box (1364)
				let estimate_px = |line: &str| -> f64 {
					line.chars()
						.map(|ch| match ch {
							' ' | '`' | '\'' | '.' | ',' | ';' | ':' | '(' | ')' | 'i' | 'l' | '!' | '|' | '/' => 4.8,
							c if c.is_ascii() => 7.4,
							'†' | '×' => 8.2,
							_ => 14.8,
						})
						.sum()
				};
				for fnb in &scene.footnotes {
					let limit = if fnb.x < 100.0 { 668.0 } else { 1350.0 };
					let r0 = fnb.x + estimate_px(fnb.lines[0]);
					let r1 = fnb.x + 26.0 + estimate_px(fnb.lines[1]);
					assert!(
						r0 <= limit && r1 <= limit,
						"footnote `{}` in {:?} exceeds horizontal limit {limit:.1} (r0={r0:.1}, r1={r1:.1})",
						fnb.id,
						lang
					);
				}

				// Verify every container route reference resolves to valid scene element IDs
				for cand in &scene.containers {
					assert!(!cand.route_edges.is_empty(), "container `{}` has empty route_edges", cand.id);
					for gid in cand.route_groups {
						assert!(scene.groups.iter().any(|g| g.id == *gid), "unknown group `{gid}` in `{}`", cand.id);
					}
					for nid in cand.route_nodes {
						assert!(scene.nodes.iter().any(|n| n.id == *nid), "unknown node `{nid}` in `{}`", cand.id);
					}
					for eid in cand.route_edges {
						assert!(scene.edges.iter().any(|e| e.id == *eid), "unknown edge `{eid}` in `{}`", cand.id);
					}
					for fid in cand.route_footnotes {
						assert!(
							scene.footnotes.iter().any(|f| f.id == *fid),
							"unknown footnote `{fid}` in `{}`",
							cand.id
						);
					}
				}

				// Standalone SVG must contain zero `<script>`, zero `C:\Users`, and valid `<title>`/`<desc>`
				let svg = render_standalone_svg(&scene, 3840, 2160);
				assert!(svg.contains("width=\"3840\" height=\"2160\""));
				assert!(svg.contains("viewBox=\"0.00 0.00 1920.00 1080.00\""));
				assert!(svg.contains("<title id=\"rmccs-svg-title\">"));
				assert!(svg.contains("<desc id=\"rmccs-svg-desc\">"));
				assert!(!svg.contains("<script"));
				assert!(!svg.contains("C:\\Users"));
				assert!(!svg.contains("http://") || svg.contains("http://www.w3.org/2000/svg"));
			}
		}
	}

	#[test]
	fn letterbox_viewbox_and_raster_memory_validation() {
		// Ultrawide 3440x1440 widens viewBox horizontally without stretching Y (1080)
		let (vx, vy, vw, vh) = compute_letterbox_viewbox(3440, 1440);
		assert!((vh - 1080.0).abs() < 1e-6);
		assert!(vw > 1920.0 && vx < 0.0 && vy.abs() < 1e-6);

		// 4:3 1600x1200 expands viewBox vertically without stretching X (1920)
		let (vx2, vy2, vw2, vh2) = compute_letterbox_viewbox(1600, 1200);
		assert!((vw2 - 1920.0).abs() < 1e-6);
		assert!(vh2 > 1080.0 && vy2 < 0.0 && vx2.abs() < 1e-6);

		assert!(validate_raster_dimensions(0, 720).is_err());
		assert!(validate_raster_dimensions(3840, 2160).is_ok());
		assert!(validate_raster_dimensions(20_000, 20_000).is_err());
	}
}
