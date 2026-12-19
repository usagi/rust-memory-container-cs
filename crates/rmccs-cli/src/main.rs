//! Generates canonical repo-root SVGs and static GitHub Pages assets (`site/assets/`).

use std::{
	env, fs,
	path::{Path, PathBuf},
	process::ExitCode,
};

use rmccs_core::{DiagramScene, Lang, ThemeId, build_web_data_json, encode_pptx, render_interactive_svg, render_standalone_svg};

fn generate_all(repo_root: &Path) -> Result<(), String> {
	// 1. Canonical repo-root standalone SVGs (1920x1080, plain Git text — zero Git LFS!)
	let root_exports = [
		(Lang::En, ThemeId::AnnularEclipse, "rust-memory-container-cs-dark.svg"),
		(Lang::En, ThemeId::MidnightSun, "rust-memory-container-cs-light.svg"),
		(Lang::Ja, ThemeId::AnnularEclipse, "rust-memory-container-cs-ja-dark.svg"),
		(Lang::Ja, ThemeId::MidnightSun, "rust-memory-container-cs-ja-light.svg"),
	];

	for (lang, theme, filename) in root_exports {
		let scene = DiagramScene::build(lang, theme);
		let svg = render_standalone_svg(&scene, 1920, 1080);
		let dest = repo_root.join(filename);
		fs::write(&dest, svg).map_err(|e| format!("failed to write `{}`: {e}", dest.display()))?;
	}

	// 2. Static GitHub Pages assets (`site/assets/svg/` interactive inline SVGs & `site/assets/data.json`)
	let site_assets = repo_root.join("site").join("assets");
	let svg_dir = site_assets.join("svg");
	if svg_dir.exists() {
		fs::remove_dir_all(&svg_dir).map_err(|e| format!("failed to clean `{}`: {e}", svg_dir.display()))?;
	}
	fs::create_dir_all(&svg_dir).map_err(|e| format!("failed to create `{}`: {e}", svg_dir.display()))?;

	for lang in Lang::ALL {
		for theme in ThemeId::ALL {
			let scene = DiagramScene::build(lang, theme);
			let interactive = render_interactive_svg(&scene);
			let inline_path = svg_dir.join(format!("{}-{}.inline.svg", lang.code(), theme.file_slug()));
			fs::write(&inline_path, interactive).map_err(|e| format!("failed to write `{}`: {e}", inline_path.display()))?;
		}
	}

	let data_json = build_web_data_json();
	let data_path = site_assets.join("data.json");
	fs::write(&data_path, data_json).map_err(|e| format!("failed to write `{}`: {e}", data_path.display()))?;

	// Keep `site/LICENSE` synchronized with repository root `LICENSE` for GitHub Pages deployment
	let root_license = fs::read_to_string(repo_root.join("LICENSE"))
		.map_err(|e| format!("failed to read root `LICENSE`: {e}"))?
		.replace("\r\n", "\n");
	let site_license_path = repo_root.join("site").join("LICENSE");
	fs::write(&site_license_path, root_license).map_err(|e| format!("failed to write `{}`: {e}", site_license_path.display()))?;

	// 1280x640 (2:1) Annular Eclipse OGP vector source rasterized to `site/assets/ogp.png` during Pages CI
	let ogp_svg = render_standalone_svg(&DiagramScene::build(Lang::En, ThemeId::AnnularEclipse), 1280, 640);
	let ogp_svg_path = site_assets.join("ogp.svg");
	fs::write(&ogp_svg_path, ogp_svg).map_err(|e| format!("failed to write `{}`: {e}", ogp_svg_path.display()))?;

	// Smoke-verify PPTX generation across themes
	for theme in ThemeId::ALL {
		let sample_pptx = encode_pptx(&DiagramScene::build(Lang::En, theme));
		if sample_pptx.len() < 1000 {
			return Err(String::from("unexpectedly small PPTX output during verification"));
		}
	}

	println!(
		"[rmccs-cli] Generated 4 root SVGs, {} site inline SVGs, and site/assets/data.json.",
		Lang::ALL.len() * ThemeId::ALL.len()
	);
	Ok(())
}

fn main() -> ExitCode {
	let root = env::args().nth(1).map_or_else(|| PathBuf::from("."), PathBuf::from);
	match generate_all(&root) {
		Ok(()) => ExitCode::SUCCESS,
		Err(err) => {
			eprintln!("error: {err}");
			ExitCode::FAILURE
		}
	}
}
