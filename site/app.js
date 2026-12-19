// Rust Memory Container Cheat-sheet (1.100.1) — Unified Viewer, Route Highlighter & Lazy WASM Exporter

const STORAGE_KEY_THEME = "un.rmccs.ui-theme";
const STORAGE_KEY_LANG = "un.rmccs.lang";

const VALID_THEME_PREFS = new Set([
	"system",
	"annular-eclipse",
	"midnight-sun",
	"the-first-dark",
	"the-first-light",
	"lunar-eclipse",
]);

const SUPPORTED_LANGS = ["en", "ja", "zh-CN", "zh-TW", "ko", "de", "fr", "es", "pt-BR"];

const LANG_NAMES = {
	"en": "English",
	"ja": "日本語",
	"zh-CN": "简体中文",
	"zh-TW": "繁體中文",
	"ko": "한국어",
	"de": "Deutsch",
	"fr": "Français",
	"es": "Español",
	"pt-BR": "Português (BR)",
};

const FORMAT_LABELS = {
	png: "PNG",
	svg: "SVG",
	webp: "WebP",
	jpeg: "JPG",
	pptx: "PPTX",
};

function parseThemePreference(stored) {
	if (stored === undefined) return "system";
	return VALID_THEME_PREFS.has(stored) ? stored : undefined;
}

function parseUrlThemeOverride() {
	try {
		let q = new URLSearchParams(window.location.search).get("theme");
		if (!q) return null;
		q = q.trim().toLowerCase();
		if (q === "dark") q = "annular-eclipse";
		if (q === "light") q = "midnight-sun";
		if (q === "first-dark") q = "the-first-dark";
		if (q === "first-light") q = "the-first-light";
		return (VALID_THEME_PREFS.has(q) && q !== "lunar-eclipse") ? q : null;
	} catch (_) {
		return null;
	}
}

function parseUrlLangOverride() {
	try {
		const q = new URLSearchParams(window.location.search).get("lang");
		if (!q) return null;
		const low = q.trim().toLowerCase();
		for (const code of SUPPORTED_LANGS) {
			if (code.toLowerCase() === low) return code;
		}
		if (low.startsWith("ja")) return "ja";
		if (low.startsWith("zh-tw") || low.startsWith("zh-hant") || low.startsWith("zh-hk")) return "zh-TW";
		if (low.startsWith("zh")) return "zh-CN";
		if (low.startsWith("ko")) return "ko";
		if (low.startsWith("de")) return "de";
		if (low.startsWith("fr")) return "fr";
		if (low.startsWith("es")) return "es";
		if (low.startsWith("pt")) return "pt-BR";
		if (low.startsWith("en")) return "en";
		return null;
	} catch (_) {
		return null;
	}
}

function parseUrlHashContainer() {
	const raw = (window.location.hash || "").replace(/^#/, "").trim();
	return raw || null;
}

function resolveTheme(preference, scheme, previous) {
	if (preference !== "system") return preference;
	if (scheme === "light") return "midnight-sun";
	if (scheme === "dark") return "annular-eclipse";
	return previous === "midnight-sun" ? previous : "annular-eclipse";
}

function themeFileSlug(resolvedTheme) {
	switch (resolvedTheme) {
		case "midnight-sun":
			return "light";
		case "the-first-dark":
			return "the-first-dark";
		case "the-first-light":
			return "the-first-light";
		default:
			return "dark";
	}
}

function exportThemeId(resolvedTheme) {
	switch (resolvedTheme) {
		case "midnight-sun":
		case "the-first-dark":
		case "the-first-light":
			return resolvedTheme;
		default:
			return "annular-eclipse";
	}
}

function swatchClassForChoice(choice) {
	switch (choice) {
		case "annular-eclipse":
			return "swatch-dot swatch-annular";
		case "midnight-sun":
			return "swatch-dot swatch-midnight";
		case "the-first-dark":
			return "swatch-dot swatch-first-dark";
		case "the-first-light":
			return "swatch-dot swatch-first-light";
		default:
			return "swatch-dot swatch-system";
	}
}

function watchSystemScheme(onUpdate) {
	if (typeof window.matchMedia !== "function") {
		onUpdate(null);
		return () => {};
	}
	const darkMq = window.matchMedia("(prefers-color-scheme: dark)");
	const lightMq = window.matchMedia("(prefers-color-scheme: light)");
	let prev;
	const refresh = () => {
		const scheme = darkMq.matches === lightMq.matches ? null : (darkMq.matches ? "dark" : "light");
		if (scheme !== prev) {
			prev = scheme;
			onUpdate(scheme);
		}
	};
	refresh();
	darkMq.addEventListener("change", refresh);
	lightMq.addEventListener("change", refresh);
	return () => {
		darkMq.removeEventListener("change", refresh);
		lightMq.removeEventListener("change", refresh);
	};
}

function detectInitialLang() {
	// URL ?lang= override takes non-destructive precedence without touching localStorage
	const urlLang = parseUrlLangOverride();
	if (urlLang) return urlLang;

	try {
		const saved = window.localStorage.getItem(STORAGE_KEY_LANG);
		if (saved && SUPPORTED_LANGS.includes(saved)) return saved;
	} catch (_) {
		// Ignore blocked storage
	}
	const candidates = navigator.languages && navigator.languages.length ? navigator.languages : [navigator.language || "en"];
	for (const raw of candidates) {
		const low = String(raw).toLowerCase();
		if (low.startsWith("ja")) return "ja";
		if (low.startsWith("zh-tw") || low.startsWith("zh-hk") || low.startsWith("zh-hant")) return "zh-TW";
		if (low.startsWith("zh")) return "zh-CN";
		if (low.startsWith("ko")) return "ko";
		if (low.startsWith("de")) return "de";
		if (low.startsWith("fr")) return "fr";
		if (low.startsWith("es")) return "es";
		if (low.startsWith("pt")) return "pt-BR";
		if (low.startsWith("en")) return "en";
	}
	return "en";
}

async function probeWebpSupport() {
	try {
		const c = document.createElement("canvas");
		c.width = 2;
		c.height = 2;
		const blob = await new Promise((resolve) => c.toBlob(resolve, "image/webp", 0.9));
		return Boolean(blob && blob.type === "image/webp");
	} catch (_) {
		return false;
	}
}

const state = {
	themePref: "system",
	resolvedTheme: "annular-eclipse",
	previousDailyTheme: undefined,
	stopSystemWatch: null,

	lang: detectInitialLang(),

	format: "png",
	preset: "1920x1080",
	width: 1920,
	height: 1080,
	lockRatio: true,
	printMode: "color", // "color" (default paper-white + deep high-density inks) | "mono" (pure K=100% #000000)

	zoomPercent: 100,
	rovingContainerId: null,
	previewTarget: null, // { kind: "container" | "node" | "edge" | "group", id: string } | null
	pinnedSubtree: null, // { kind: "node" | "edge" | "group", id: string } | null
	hoverIntentTimer: null,
	selectedContainerId: null,
	inspectorSource: "svg", // "svg" | "table"
	openPopover: null, // "theme" | "lang" | "export" | null
	exportInProgress: false,
	userToggledDisclosure: false,
	copyTimer: null,

	appData: null,
	containerMap: new Map(),
	svgCache: new Map(),
	inFlightSvgFetches: new Map(),
	loadedDiagramKey: null,
	wasmPromise: null,
};

const dom = {
	btnThemeMenu: document.getElementById("btn-theme-menu"),
	popoverTheme: document.getElementById("popover-theme"),
	activeThemeSwatch: document.getElementById("active-theme-swatch"),
	activeThemeLabel: document.getElementById("active-theme-label"),
	optThemeSystem: document.getElementById("opt-theme-system"),
	optThemeAnnular: document.getElementById("opt-theme-annular"),
	optThemeMidnight: document.getElementById("opt-theme-midnight"),
	themeItems: Array.from(document.querySelectorAll("[data-theme-choice]")),

	btnLangMenu: document.getElementById("btn-lang-menu"),
	popoverLang: document.getElementById("popover-lang"),
	activeLangLabel: document.getElementById("active-lang-label"),
	langItems: Array.from(document.querySelectorAll("[data-lang-choice]")),

	btnExportMenu: document.getElementById("btn-export-menu"),
	popoverExport: document.getElementById("popover-export"),
	lblExportTrigger: document.getElementById("lbl-export-trigger"),
	lblFormat: document.getElementById("lbl-format"),
	lblResolution: document.getElementById("lbl-resolution"),
	resolutionBlock: document.getElementById("resolution-block"),
	fmtPills: Array.from(document.querySelectorAll("[data-fmt]")),
	pillWebp: document.getElementById("pill-webp"),
	presetPills: Array.from(document.querySelectorAll("[data-preset]")),
	pillCustomSize: document.getElementById("pill-custom-size"),
	customDimsRow: document.getElementById("custom-dims-row"),
	inputWidth: document.getElementById("input-width"),
	inputHeight: document.getElementById("input-height"),
	btnLockRatio: document.getElementById("btn-lock-ratio"),
	txtLockRatio: document.getElementById("txt-lock-ratio"),
	btnDownloadNow: document.getElementById("btn-download-now"),
	txtDownloadCta: document.getElementById("txt-download-cta"),
	exportErrorMsg: document.getElementById("export-error-msg"),
	lblPrintHeading: document.getElementById("lbl-print-heading"),
	lblPrintHint: document.getElementById("lbl-print-hint"),
	pillPrintMono: document.getElementById("pill-print-mono"),
	pillPrintColor: document.getElementById("pill-print-color"),
	printPills: Array.from(document.querySelectorAll("[data-print-choice]")),
	btnPrintNow: document.getElementById("btn-print-now"),
	txtPrintAction: document.getElementById("txt-print-action"),

	viewport: document.getElementById("diagram-viewport"),
	stage: document.getElementById("diagram-stage"),
	btnZoomOut: document.getElementById("btn-zoom-out"),
	btnZoomReset: document.getElementById("btn-zoom-reset"),
	btnZoomIn: document.getElementById("btn-zoom-in"),

	inspectorSheet: document.getElementById("inspector-sheet"),
	inspSig: document.getElementById("insp-sig"),
	inspPlacement: document.getElementById("insp-placement"),
	inspDocLink: document.getElementById("insp-doc-link"),
	btnCopyCode: document.getElementById("btn-copy-code"),
	inspPath: document.getElementById("insp-path"),
	inspCode: document.getElementById("insp-code"),
	btnCloseInspector: document.getElementById("btn-close-inspector"),

	refDisclosure: document.getElementById("ref-disclosure"),
	lblRefToggle: document.getElementById("lbl-ref-toggle"),
	pathsTbody: document.getElementById("paths-tbody"),
};

function currentUi() {
	return state.appData?.ui?.[state.lang] || state.appData?.ui?.en || null;
}

function themeLabelForChoice(choice) {
	const ui = currentUi();
	switch (choice) {
		case "annular-eclipse":
			return ui ? ui.themeAnnular : "Annular Eclipse (Dark)";
		case "midnight-sun":
			return ui ? ui.themeMidnight : "Midnight Sun (Light)";
		case "the-first-dark":
			return "The First (Dark)";
		case "the-first-light":
			return "The First (Light)";
		default:
			return ui ? ui.themeSystem : "System";
	}
}

function triggerButtonForPopover(kind) {
	if (kind === "theme") return dom.btnThemeMenu;
	if (kind === "lang") return dom.btnLangMenu;
	if (kind === "export") return dom.btnExportMenu;
	return null;
}

function closeAllPopovers(restoreFocus = false) {
	const prevKind = state.openPopover;
	state.openPopover = null;
	const pairs = [
		[dom.btnThemeMenu, dom.popoverTheme],
		[dom.btnLangMenu, dom.popoverLang],
		[dom.btnExportMenu, dom.popoverExport],
	];
	for (const [btn, pop] of pairs) {
		btn.setAttribute("aria-expanded", "false");
		pop.hidden = true;
	}
	dom.exportErrorMsg.hidden = true;
	if (restoreFocus && prevKind) {
		triggerButtonForPopover(prevKind)?.focus({ preventScroll: true });
	}
}

function togglePopover(kind) {
	if (state.openPopover === kind) {
		closeAllPopovers(false);
		return;
	}
	closeAllPopovers(false);
	state.openPopover = kind;
	if (kind === "theme") {
		dom.btnThemeMenu.setAttribute("aria-expanded", "true");
		dom.popoverTheme.hidden = false;
	} else if (kind === "lang") {
		dom.btnLangMenu.setAttribute("aria-expanded", "true");
		dom.popoverLang.hidden = false;
	} else if (kind === "export") {
		dom.btnExportMenu.setAttribute("aria-expanded", "true");
		dom.popoverExport.hidden = false;
	}
}

function updateMenuChecks(items, attr, activeValue) {
	for (const item of items) {
		const active = item.getAttribute(attr) === activeValue;
		item.setAttribute("aria-checked", active ? "true" : "false");
		const check = item.querySelector(".menu-check");
		if (check) check.textContent = active ? "✓" : "";
	}
}

function updatePillGroup(pills, attr, activeValue) {
	for (const pill of pills) {
		const active = pill.getAttribute(attr) === activeValue;
		pill.setAttribute("aria-checked", active ? "true" : "false");
	}
}

function updateDownloadCtaText() {
	const ui = currentUi();
	if (state.exportInProgress) {
		dom.txtDownloadCta.textContent = ui ? ui.busyAction : "Generating…";
		return;
	}
	const fmtName = FORMAT_LABELS[state.format] || "PNG";
	const verb = ui ? ui.downloadAction : "Download";
	const dims = state.format === "pptx" ? "16:9" : `${state.width}×${state.height}`;
	if (state.lang === "ja") {
		dom.txtDownloadCta.textContent = `${fmtName} を${verb} · ${dims}`;
	} else if (state.lang === "ko") {
		dom.txtDownloadCta.textContent = `${fmtName} ${verb} · ${dims}`;
	} else {
		dom.txtDownloadCta.textContent = `${verb} ${fmtName} · ${dims}`;
	}
}

function syncExportControls() {
	updatePillGroup(dom.fmtPills, "data-fmt", state.format);
	updatePillGroup(dom.presetPills, "data-preset", state.preset);
	updatePillGroup(dom.printPills, "data-print-choice", state.printMode);
	document.documentElement.setAttribute("data-print-mode", state.printMode);
	dom.resolutionBlock.hidden = state.format === "pptx";
	dom.customDimsRow.hidden = state.preset !== "custom";
	dom.btnLockRatio.setAttribute("aria-pressed", state.lockRatio ? "true" : "false");
	dom.exportErrorMsg.hidden = true;
	updateDownloadCtaText();
}

function applyUiStrings() {
	const ui = currentUi();
	document.documentElement.lang = state.lang;
	dom.activeLangLabel.textContent = LANG_NAMES[state.lang] || state.lang;
	updateMenuChecks(dom.langItems, "data-lang-choice", state.lang);

	if (ui) {
		dom.btnThemeMenu.setAttribute("aria-label", ui.themeLabel);
		dom.popoverTheme.setAttribute("aria-label", ui.themeLabel);
		dom.optThemeSystem.textContent = ui.themeSystem;
		dom.optThemeAnnular.textContent = ui.themeAnnular;
		dom.optThemeMidnight.textContent = ui.themeMidnight;

		dom.btnLangMenu.setAttribute("aria-label", ui.langLabel);
		dom.popoverLang.setAttribute("aria-label", ui.langLabel);

		dom.lblExportTrigger.textContent = ui.exportBtn;
		dom.lblFormat.textContent = ui.format;
		dom.lblResolution.textContent = ui.resolution;
		dom.pillCustomSize.textContent = ui.customSize;
		dom.txtLockRatio.textContent = ui.lockRatio;
		dom.lblPrintHeading.textContent = ui.printHeading;
		dom.pillPrintMono.textContent = ui.printMono;
		dom.pillPrintColor.textContent = ui.printColor;
		dom.lblPrintHint.textContent = ui.printHint;
		dom.txtPrintAction.textContent = ui.printAction;
		dom.lblRefToggle.textContent = ui.referenceToggle;
		dom.btnCopyCode.textContent = ui.copy;
		dom.btnCloseInspector.setAttribute("aria-label", ui.close);
	}

	dom.activeThemeSwatch.className = swatchClassForChoice(state.themePref);
	dom.activeThemeLabel.textContent = themeLabelForChoice(state.themePref);
	updateMenuChecks(dom.themeItems, "data-theme-choice", state.themePref);

	syncExportControls();
	renderPathsTable();
	refreshInspectorContent();
}

function applyThemeChoice(choice, persistToStorage) {
	if (state.stopSystemWatch) {
		state.stopSystemWatch();
		state.stopSystemWatch = null;
	}
	state.themePref = choice;

	if (persistToStorage) {
		try {
			window.localStorage.setItem(STORAGE_KEY_THEME, choice);
		} catch (_) {
			// Ignore blocked storage
		}
	}

	dom.activeThemeSwatch.className = swatchClassForChoice(choice);
	dom.activeThemeLabel.textContent = themeLabelForChoice(choice);
	updateMenuChecks(dom.themeItems, "data-theme-choice", choice);

	const applyResolved = (theme) => {
		state.resolvedTheme = theme;
		if (theme === "annular-eclipse" || theme === "midnight-sun") {
			state.previousDailyTheme = theme;
		}
		document.documentElement.setAttribute("data-un-theme", theme);
		void refreshDiagramPreview();
	};

	if (choice !== "system") {
		applyResolved(choice);
	} else {
		state.stopSystemWatch = watchSystemScheme((scheme) => {
			applyResolved(resolveTheme("system", scheme, state.previousDailyTheme));
		});
	}
}

function initStoredTheme() {
	// Non-destructive ?theme= URL override takes precedence without overwriting localStorage
	const urlOverride = parseUrlThemeOverride();
	if (urlOverride) {
		applyThemeChoice(urlOverride, false);
		return;
	}

	let raw;
	try {
		const v = window.localStorage.getItem(STORAGE_KEY_THEME);
		raw = v === null ? undefined : v;
	} catch (_) {
		applyThemeChoice("system", false);
		return;
	}

	const parsed = parseThemePreference(raw);
	if (parsed === undefined) {
		// Per UNArtDesign 1.1 / 1.2: never overwrite unrecognized storage values
		applyThemeChoice("system", false);
		return;
	}
	applyThemeChoice(parsed, false);
}

async function fetchInlineSvg(lang, slug) {
	const key = `${lang}-${slug}`;
	if (state.svgCache.has(key)) {
		return state.svgCache.get(key);
	}
	if (state.inFlightSvgFetches.has(key)) {
		return state.inFlightSvgFetches.get(key);
	}
	const promise = (async () => {
		const resp = await fetch(`./assets/svg/${key}.inline.svg`);
		if (!resp.ok) {
			throw new Error(`HTTP ${resp.status} loading ${key}.inline.svg`);
		}
		const text = await resp.text();
		state.svgCache.set(key, text);
		return text;
	})();
	state.inFlightSvgFetches.set(key, promise);
	try {
		return await promise;
	} finally {
		state.inFlightSvgFetches.delete(key);
	}
}

function syncRovingTabindex() {
	const items = Array.from(dom.stage.querySelectorAll(".rmccs-candidate"));
	if (!items.length) return;

	const targetId =
		state.rovingContainerId ||
		state.selectedContainerId ||
		items[0].getAttribute("data-container-id");

	let matched = false;
	for (const el of items) {
		const isTarget = el.getAttribute("data-container-id") === targetId;
		el.setAttribute("tabindex", isTarget ? "0" : "-1");
		if (isTarget) matched = true;
	}
	if (!matched) {
		items[0].setAttribute("tabindex", "0");
		state.rovingContainerId = items[0].getAttribute("data-container-id");
	} else {
		state.rovingContainerId = targetId;
	}
}

function clearHoverIntent() {
	if (state.hoverIntentTimer) {
		clearTimeout(state.hoverIntentTimer);
		state.hoverIntentTimer = null;
	}
}

function computeActiveSubgraph(target) {
	if (!target || !state.appData) return null;
	const containers = state.appData.containers || [];
	let matched;
	switch (target.kind) {
		case "container":
			matched = containers.filter((c) => c.id === target.id);
			break;
		case "node":
			matched = containers.filter((c) => c.route?.nodes?.includes(target.id));
			break;
		case "edge":
			matched = containers.filter((c) => c.route?.edges?.includes(target.id));
			break;
		case "group":
			matched = containers.filter((c) => c.route?.groups?.includes(target.id));
			break;
		default:
			matched = [];
	}
	if (!matched.length) return null;

	const subgraph = {
		cands: new Set(),
		groups: new Set(),
		nodes: new Set(),
		edges: new Set(),
		footnotes: new Set(),
	};
	for (const c of matched) {
		subgraph.cands.add(c.id);
		for (const g of c.route?.groups || []) subgraph.groups.add(g);
		for (const n of c.route?.nodes || []) subgraph.nodes.add(n);
		for (const e of c.route?.edges || []) subgraph.edges.add(e);
		for (const f of c.route?.footnotes || []) subgraph.footnotes.add(f);
	}
	return subgraph;
}

function syncDiagramSelectionAndRoute() {
	const svg = dom.stage.querySelector("svg");
	if (!svg) return;

	// 1. Update locked [data-selected="true"] on containers & [data-pinned="true"] on intermediate nodes/edges
	for (const el of svg.querySelectorAll(".rmccs-candidate")) {
		const id = el.getAttribute("data-container-id");
		if (state.selectedContainerId && id === state.selectedContainerId) {
			el.setAttribute("data-selected", "true");
		} else {
			el.removeAttribute("data-selected");
		}
	}
	for (const el of svg.querySelectorAll("[data-pinned]")) {
		el.removeAttribute("data-pinned");
	}
	if (state.pinnedSubtree) {
		const pinPrefix =
			state.pinnedSubtree.kind === "node"
				? "node-"
				: state.pinnedSubtree.kind === "edge"
					? "edge-"
					: "grp-";
		svg.querySelector(`#${pinPrefix}${CSS.escape(state.pinnedSubtree.id)}`)?.setAttribute("data-pinned", "true");
	}

	// 2. Resolve active highlight target (container preview > unlocked subtree preview > locked container > pinned subtree)
	const activeTarget =
		state.previewTarget ||
		(state.selectedContainerId ? { kind: "container", id: state.selectedContainerId } : null) ||
		state.pinnedSubtree;

	for (const el of svg.querySelectorAll("[data-route-active]")) {
		el.removeAttribute("data-route-active");
	}

	const subgraph = computeActiveSubgraph(activeTarget);

	// Update table selection & subtree matching rows
	if (subgraph) {
		dom.pathsTbody.setAttribute("data-filtering", "true");
	} else {
		dom.pathsTbody.removeAttribute("data-filtering");
	}
	for (const tr of dom.pathsTbody.querySelectorAll("tr.clickable-row")) {
		const id = tr.getAttribute("data-row-id");
		if (state.selectedContainerId && id === state.selectedContainerId) {
			tr.setAttribute("data-selected", "true");
		} else {
			tr.removeAttribute("data-selected");
		}
		if (subgraph?.cands.has(id)) {
			tr.setAttribute("data-route-match", "true");
		} else {
			tr.removeAttribute("data-route-match");
		}
	}

	if (!subgraph) {
		svg.removeAttribute("data-highlighting");
		return;
	}

	svg.setAttribute("data-highlighting", "true");
	for (const cid of subgraph.cands) {
		svg.querySelector(`#cand-${CSS.escape(cid)}`)?.setAttribute("data-route-active", "true");
	}
	for (const gid of subgraph.groups) {
		svg.querySelector(`#grp-${CSS.escape(gid)}`)?.setAttribute("data-route-active", "true");
	}
	for (const nid of subgraph.nodes) {
		svg.querySelector(`#node-${CSS.escape(nid)}`)?.setAttribute("data-route-active", "true");
	}
	for (const eid of subgraph.edges) {
		svg.querySelector(`#edge-${CSS.escape(eid)}`)?.setAttribute("data-route-active", "true");
	}
	for (const fid of subgraph.footnotes) {
		svg.querySelector(`#${CSS.escape(fid)}`)?.setAttribute("data-route-active", "true");
	}
}

async function refreshDiagramPreview() {
	const slug = themeFileSlug(state.resolvedTheme);
	const key = `${state.lang}-${slug}`;
	if (state.loadedDiagramKey === key) return;

	const prevScrollLeft = dom.viewport.scrollLeft;
	const prevScrollTop = dom.viewport.scrollTop;
	const activeEl = document.activeElement;
	const focusedContainerId = activeEl?.closest?.(".rmccs-candidate")?.getAttribute("data-container-id");

	try {
		const svgMarkup = await fetchInlineSvg(state.lang, slug);
		dom.stage.innerHTML = svgMarkup;
		state.loadedDiagramKey = key;

		applyZoom(state.zoomPercent, false);
		dom.viewport.scrollLeft = prevScrollLeft;
		dom.viewport.scrollTop = prevScrollTop;

		bindSvgContainerEvents();
		syncRovingTabindex();
		syncDiagramSelectionAndRoute();

		if (focusedContainerId) {
			const restored = dom.stage.querySelector(`.rmccs-candidate[data-container-id="${CSS.escape(focusedContainerId)}"]`);
			if (restored) restored.focus({ preventScroll: true });
		}
	} catch (err) {
		console.error(err);
	}
}

function moveRovingFocusBy(delta, absoluteIndex = null) {
	const items = Array.from(dom.stage.querySelectorAll(".rmccs-candidate"));
	if (!items.length) return;
	const curIdx = Math.max(
		0,
		items.findIndex((el) => el.getAttribute("data-container-id") === state.rovingContainerId),
	);
	const nextIdx =
		absoluteIndex !== null
			? Math.max(0, Math.min(items.length - 1, absoluteIndex))
			: (curIdx + delta + items.length) % items.length;
	const target = items[nextIdx];
	const nextId = target.getAttribute("data-container-id");
	state.rovingContainerId = nextId;
	syncRovingTabindex();
	target.focus();
}

function scheduleSubtreePreview(kind, id) {
	// Never strobe/override when the user has already locked a container or pinned a subtree
	if (state.selectedContainerId || state.pinnedSubtree) return;
	clearHoverIntent();
	state.hoverIntentTimer = setTimeout(() => {
		state.hoverIntentTimer = null;
		if (!state.selectedContainerId && !state.pinnedSubtree) {
			state.previewTarget = { kind, id };
			syncDiagramSelectionAndRoute();
		}
	}, 75);
}

function clearSubtreePreview(kind, id) {
	clearHoverIntent();
	if (state.previewTarget && state.previewTarget.kind === kind && state.previewTarget.id === id) {
		state.previewTarget = null;
		syncDiagramSelectionAndRoute();
	}
}

function togglePinnedSubtree(kind, id) {
	clearHoverIntent();
	state.previewTarget = null;

	if (state.pinnedSubtree && state.pinnedSubtree.kind === kind && state.pinnedSubtree.id === id) {
		state.pinnedSubtree = null;
		syncDiagramSelectionAndRoute();
		return;
	}

	// Switching to a pinned subtree closes any single-container inspector cleanly
	if (state.selectedContainerId) {
		state.selectedContainerId = null;
		dom.inspectorSheet.hidden = true;
		removeInlineTableDetail();
		syncUrlHash(null);
	}
	state.pinnedSubtree = { kind, id };
	syncDiagramSelectionAndRoute();
}

function bindSvgContainerEvents() {
	// 1. Right-hand & top-right container candidates (instant preview, click/Enter opens detail strip)
	const items = dom.stage.querySelectorAll(".rmccs-candidate");
	for (const el of items) {
		const id = el.getAttribute("data-container-id");

		el.addEventListener("pointerenter", () => {
			clearHoverIntent();
			state.previewTarget = { kind: "container", id };
			syncDiagramSelectionAndRoute();
		});
		el.addEventListener("pointerleave", () => {
			if (state.previewTarget?.kind === "container" && state.previewTarget.id === id) {
				state.previewTarget = null;
				syncDiagramSelectionAndRoute();
			}
		});
		el.addEventListener("focus", () => {
			clearHoverIntent();
			state.rovingContainerId = id;
			state.previewTarget = { kind: "container", id };
			syncRovingTabindex();
			syncDiagramSelectionAndRoute();
		});
		el.addEventListener("blur", () => {
			if (state.previewTarget?.kind === "container" && state.previewTarget.id === id) {
				state.previewTarget = null;
				syncDiagramSelectionAndRoute();
			}
		});

		el.addEventListener("click", (ev) => {
			ev.stopPropagation();
			state.rovingContainerId = id;
			syncRovingTabindex();
			if (state.selectedContainerId === id && !dom.inspectorSheet.hidden) {
				closeInspector(false);
			} else {
				selectContainer(id, "svg", false);
			}
		});

		el.addEventListener("keydown", (ev) => {
			if (ev.key === "ArrowDown" || ev.key === "ArrowRight") {
				ev.preventDefault();
				moveRovingFocusBy(1);
			} else if (ev.key === "ArrowUp" || ev.key === "ArrowLeft") {
				ev.preventDefault();
				moveRovingFocusBy(-1);
			} else if (ev.key === "Home") {
				ev.preventDefault();
				moveRovingFocusBy(0, 0);
			} else if (ev.key === "End") {
				ev.preventDefault();
				moveRovingFocusBy(0, 999);
			} else if (ev.key === "Enter" || ev.key === " ") {
				ev.preventDefault();
				selectContainer(id, "svg", true);
			} else if (ev.key === "Tab" && !ev.shiftKey && !dom.inspectorSheet.hidden) {
				// Direct 1-Tab bridge from roving SVG container straight into detail strip actions (instead of 23 Tabs!)
				ev.preventDefault();
				dom.inspDocLink.focus();
			}
		});
	}

	// 2. Intermediate decision nodes (`Threads`, `Ownership`, `Allocate`, `Interior-mutability`, `Mutable`, `Type / Init`, `R/W`)
	for (const nodeEl of dom.stage.querySelectorAll(".rmccs-node")) {
		const rawId = nodeEl.id || "";
		const id = rawId.startsWith("node-") ? rawId.slice(5) : rawId;
		if (!id) continue;

		nodeEl.addEventListener("pointerenter", () => scheduleSubtreePreview("node", id));
		nodeEl.addEventListener("pointerleave", () => clearSubtreePreview("node", id));
		nodeEl.addEventListener("click", (ev) => {
			ev.stopPropagation();
			togglePinnedSubtree("node", id);
		});
	}

	// 3. Directed edges & branch `<...>` labels (`<single>`, `<multiple>`, `<unique: static/scope>`, `<heap>`, etc.)
	for (const edgeEl of dom.stage.querySelectorAll(".rmccs-edge")) {
		const rawId = edgeEl.id || "";
		const id = rawId.startsWith("edge-") ? rawId.slice(5) : rawId;
		if (!id) continue;

		edgeEl.addEventListener("pointerenter", () => scheduleSubtreePreview("edge", id));
		edgeEl.addEventListener("pointerleave", () => clearSubtreePreview("edge", id));
		edgeEl.addEventListener("click", (ev) => {
			ev.stopPropagation();
			togglePinnedSubtree("edge", id);
		});
	}

	// 4. Top-right "References & Clone-on-Write" caption
	const refCaption = dom.stage.querySelector("#grp-references-group > text");
	if (refCaption) {
		refCaption.addEventListener("pointerenter", () => scheduleSubtreePreview("group", "references-group"));
		refCaption.addEventListener("pointerleave", () => clearSubtreePreview("group", "references-group"));
		refCaption.addEventListener("click", (ev) => {
			ev.stopPropagation();
			togglePinnedSubtree("group", "references-group");
		});
	}
}

function syncUrlHash(containerId) {
	try {
		const url = new URL(window.location.href);
		url.hash = containerId ? `#${containerId}` : "";
		window.history.replaceState(null, "", url.toString());
	} catch (_) {
		// Ignore restricted history environments
	}
}

function removeInlineTableDetail() {
	dom.pathsTbody.querySelector("tr.inline-detail-row")?.remove();
}

function mountInlineTableDetail(item, moveFocus) {
	removeInlineTableDetail();
	const hostRow = dom.pathsTbody.querySelector(`tr.clickable-row[data-row-id="${CSS.escape(item.id)}"]`);
	if (!hostRow) return false;

	const ui = currentUi();
	const detailTr = document.createElement("tr");
	detailTr.className = "inline-detail-row";

	const td = document.createElement("td");
	td.colSpan = 4;

	const bar = document.createElement("div");
	bar.className = "inline-detail-bar";

	const badge = document.createElement("span");
	badge.className = "inspector-badge";
	badge.textContent = item.placement;

	const actions = document.createElement("div");
	actions.className = "inline-detail-actions";

	const docLink = document.createElement("a");
	docLink.className = "docs-pill";
	docLink.href = item.docUrl;
	docLink.target = "_blank";
	docLink.rel = "noopener";
	docLink.textContent = "std docs ↗";

	const copyBtn = document.createElement("button");
	copyBtn.type = "button";
	copyBtn.className = "docs-pill";
	copyBtn.textContent = ui ? ui.copy : "Copy";
	copyBtn.addEventListener("click", async () => {
		try {
			await navigator.clipboard.writeText(item.code);
			copyBtn.textContent = ui ? ui.copied : "Copied ✓";
			setTimeout(() => {
				const curUi = currentUi();
				copyBtn.textContent = curUi ? curUi.copy : "Copy";
			}, 1600);
		} catch (_) {}
	});

	const jumpBtn = document.createElement("button");
	jumpBtn.type = "button";
	jumpBtn.className = "docs-pill";
	jumpBtn.textContent = "↑ SVG";
	jumpBtn.addEventListener("click", () => {
		state.inspectorSource = "svg";
		removeInlineTableDetail();
		refreshInspectorContent();
		dom.viewport.scrollIntoView({ behavior: "smooth", block: "start" });
	});

	const closeBtn = document.createElement("button");
	closeBtn.type = "button";
	closeBtn.className = "close-btn";
	closeBtn.setAttribute("aria-label", ui ? ui.close : "Close");
	closeBtn.textContent = "×";
	closeBtn.addEventListener("click", () => closeInspector(true));

	actions.append(docLink, copyBtn, jumpBtn, closeBtn);
	bar.append(badge, actions);

	const pre = document.createElement("pre");
	pre.className = "inspector-code";
	const code = document.createElement("code");
	code.textContent = item.code;
	pre.appendChild(code);

	td.append(bar, pre);
	detailTr.appendChild(td);
	hostRow.insertAdjacentElement("afterend", detailTr);

	if (moveFocus) {
		docLink.focus({ preventScroll: true });
	}
	return true;
}

function selectContainer(id, source = "svg", moveFocusToDetails = false, updateHash = true) {
	if (!state.containerMap.has(id)) return;
	clearHoverIntent();
	// Toggle closed if clicking the same already-open row in the table
	if (source === "table" && state.selectedContainerId === id && state.inspectorSource === "table") {
		if (dom.pathsTbody.querySelector("tr.inline-detail-row")) {
			closeInspector(moveFocusToDetails);
			return;
		}
	}
	state.pinnedSubtree = null;
	state.previewTarget = null;
	state.selectedContainerId = id;
	state.rovingContainerId = id;
	state.inspectorSource = source;
	syncRovingTabindex();
	refreshInspectorContent(moveFocusToDetails);
	syncDiagramSelectionAndRoute();

	if (updateHash) {
		syncUrlHash(id);
	}

	if (moveFocusToDetails && source === "svg") {
		dom.inspDocLink.focus({ preventScroll: false });
	}
}

function closeInspector(restoreFocus = true) {
	clearHoverIntent();
	const prevId = state.selectedContainerId;
	const prevSource = state.inspectorSource;
	state.selectedContainerId = null;
	state.pinnedSubtree = null;
	state.previewTarget = null;
	dom.inspectorSheet.hidden = true;
	removeInlineTableDetail();
	syncDiagramSelectionAndRoute();
	syncUrlHash(null);

	if (restoreFocus && prevId) {
		if (prevSource === "table" && dom.refDisclosure.open) {
			const row = dom.pathsTbody.querySelector(`tr.clickable-row[data-row-id="${CSS.escape(prevId)}"]`);
			if (row) {
				row.focus({ preventScroll: true });
				return;
			}
		}
		const svgCand = dom.stage.querySelector(`.rmccs-candidate[data-container-id="${CSS.escape(prevId)}"]`);
		svgCand?.focus({ preventScroll: true });
	}
}

function refreshInspectorContent(moveInlineFocus = false) {
	if (!state.selectedContainerId || !state.appData) {
		dom.inspectorSheet.hidden = true;
		removeInlineTableDetail();
		return;
	}
	const item = state.containerMap.get(state.selectedContainerId);
	if (!item) {
		dom.inspectorSheet.hidden = true;
		removeInlineTableDetail();
		return;
	}

	if (state.inspectorSource === "table" && dom.refDisclosure.open) {
		dom.inspectorSheet.hidden = true;
		if (mountInlineTableDetail(item, moveInlineFocus)) {
			return;
		}
	}

	removeInlineTableDetail();
	dom.inspectorSheet.hidden = false;
	dom.inspSig.textContent = item.companion ? `${item.signature} ${item.companion}` : item.signature;
	dom.inspPlacement.textContent = item.placement;
	dom.inspDocLink.href = item.docUrl;
	dom.inspPath.textContent = item.paths[state.lang] || item.paths.en || "";
	dom.inspCode.textContent = item.code;

	const ui = currentUi();
	if (ui && !state.copyTimer) {
		dom.btnCopyCode.textContent = ui.copy;
	}
}

function renderPathsTable() {
	if (!state.appData) return;
	const frag = document.createDocumentFragment();

	for (const c of state.appData.containers) {
		const tr = document.createElement("tr");
		tr.className = "clickable-row";
		tr.setAttribute("data-row-id", c.id);
		if (state.selectedContainerId === c.id) {
			tr.setAttribute("data-selected", "true");
		}
		tr.tabIndex = 0;

		tr.addEventListener("pointerenter", () => {
			clearHoverIntent();
			state.previewTarget = { kind: "container", id: c.id };
			syncDiagramSelectionAndRoute();
		});
		tr.addEventListener("pointerleave", () => {
			if (state.previewTarget?.kind === "container" && state.previewTarget.id === c.id) {
				state.previewTarget = null;
				syncDiagramSelectionAndRoute();
			}
		});
		tr.addEventListener("click", () => selectContainer(c.id, "table", false));
		tr.addEventListener("keydown", (ev) => {
			if (ev.key === "Enter" || ev.key === " ") {
				ev.preventDefault();
				selectContainer(c.id, "table", true);
			}
		});

		const tdSig = document.createElement("td");
		tdSig.className = "cell-sig";
		const codeEl = document.createElement("code");
		codeEl.textContent = c.companion ? `${c.signature} ${c.companion}` : c.signature;
		tdSig.appendChild(codeEl);

		const tdCat = document.createElement("td");
		tdCat.className = "cell-cat";
		tdCat.textContent = c.placement;

		const tdPath = document.createElement("td");
		tdPath.className = "cell-path";
		tdPath.textContent = c.paths[state.lang] || c.paths.en || "";

		const tdDoc = document.createElement("td");
		tdDoc.className = "cell-doc";
		const a = document.createElement("a");
		a.className = "ext-link";
		a.href = c.docUrl;
		a.target = "_blank";
		a.rel = "noopener";
		a.textContent = "std ↗";
		a.addEventListener("click", (ev) => ev.stopPropagation());
		tdDoc.appendChild(a);

		tr.append(tdSig, tdCat, tdPath, tdDoc);
		frag.appendChild(tr);
	}
	dom.pathsTbody.replaceChildren(frag);
}

function applyZoom(nextPercent, preserveCenter = true) {
	const clamped = Math.max(50, Math.min(300, nextPercent));
	const vp = dom.viewport;

	const prevW = Math.max(1, vp.scrollWidth);
	const prevH = Math.max(1, vp.scrollHeight);
	const centerRatioX = (vp.scrollLeft + vp.clientWidth * 0.5) / prevW;
	const centerRatioY = (vp.scrollTop + vp.clientHeight * 0.5) / prevH;

	state.zoomPercent = clamped;
	dom.btnZoomReset.textContent = `${clamped}%`;

	if (clamped === 100) {
		dom.stage.style.width = "100%";
		vp.classList.remove("is-pannable");
	} else {
		dom.stage.style.width = `${clamped}%`;
		vp.classList.toggle("is-pannable", clamped > 100);
	}

	if (preserveCenter && clamped > 100) {
		vp.scrollLeft = Math.max(0, centerRatioX * vp.scrollWidth - vp.clientWidth * 0.5);
		vp.scrollTop = Math.max(0, centerRatioY * vp.scrollHeight - vp.clientHeight * 0.5);
	} else if (clamped <= 100) {
		vp.scrollLeft = 0;
		vp.scrollTop = 0;
	}
}

function setDimensions(w, h) {
	const cw = Math.max(64, Math.min(16384, Math.round(Number(w) || 1920)));
	const ch = Math.max(64, Math.min(16384, Math.round(Number(h) || 1080)));
	state.width = cw;
	state.height = ch;
	dom.inputWidth.value = String(cw);
	dom.inputHeight.value = String(ch);

	const exactKey = `${cw}x${ch}`;
	const known = ["1280x720", "1920x1080", "2560x1440", "3840x2160"];
	if (state.preset !== "custom" && !known.includes(exactKey)) {
		state.preset = "custom";
	}
	syncExportControls();
}

async function ensureWasmModule() {
	if (!state.wasmPromise) {
		state.wasmPromise = (async () => {
			const mod = await import("./pkg/rmccs_wasm.js");
			await mod.default();
			return mod;
		})().catch((err) => {
			state.wasmPromise = null;
			throw err;
		});
	}
	return state.wasmPromise;
}

function triggerDownload(blob, filename) {
	const url = URL.createObjectURL(blob);
	const a = document.createElement("a");
	a.href = url;
	a.download = filename;
	document.body.appendChild(a);
	a.click();
	a.remove();
	setTimeout(() => URL.revokeObjectURL(url), 15_000);
}

async function rasterizeSvgToBlob(svgText, width, height, format) {
	const svgBlob = new Blob([svgText], { type: "image/svg+xml;charset=utf-8" });
	const svgUrl = URL.createObjectURL(svgBlob);
	try {
		const img = new Image();
		img.decoding = "async";
		await new Promise((resolve, reject) => {
			img.onload = resolve;
			img.onerror = () => reject(new Error("SVG image decode failed in browser"));
			img.src = svgUrl;
		});

		const canvas = document.createElement("canvas");
		canvas.width = width;
		canvas.height = height;
		const ctx = canvas.getContext("2d", { alpha: format !== "jpeg" });
		if (!ctx) throw new Error("2D Canvas context unavailable");
		ctx.imageSmoothingEnabled = true;
		ctx.imageSmoothingQuality = "high";
		ctx.drawImage(img, 0, 0, width, height);

		const mime = format === "webp" ? "image/webp" : (format === "jpeg" ? "image/jpeg" : "image/png");
		const quality = format === "png" ? undefined : 0.94;
		const outBlob = await new Promise((resolve) => canvas.toBlob(resolve, mime, quality));
		if (!outBlob) {
			throw new Error(`Canvas encoding failed for ${mime} at ${width}×${height}`);
		}
		return outBlob;
	} finally {
		URL.revokeObjectURL(svgUrl);
	}
}

async function handleExport() {
	if (state.exportInProgress) return;

	// Snapshot export parameters at click time (exports always come cleanly from WASM without UI route dimming)
	const snapLang = state.lang;
	const snapTheme = exportThemeId(state.resolvedTheme);
	const snapSlug = themeFileSlug(state.resolvedTheme);
	const snapW = Math.round(Number(dom.inputWidth.value) || state.width);
	const snapH = Math.round(Number(dom.inputHeight.value) || state.height);
	const snapFormat = state.format;

	state.exportInProgress = true;
	dom.btnDownloadNow.disabled = true;
	dom.btnDownloadNow.setAttribute("aria-busy", "true");
	dom.exportErrorMsg.hidden = true;
	updateDownloadCtaText();

	try {
		const wasm = await ensureWasmModule();
		const rustVer = state.appData?.version || "1.100.1";
		const baseName = `rust-memory-container-cs-${rustVer}-${snapLang}-${snapSlug}`;

		if (snapFormat === "svg") {
			const svgText = wasm.export_standalone_svg(snapLang, snapTheme, snapW, snapH);
			const blob = new Blob([svgText], { type: "image/svg+xml;charset=utf-8" });
			triggerDownload(blob, `${baseName}-${snapW}x${snapH}.svg`);
		} else if (snapFormat === "pptx") {
			const pptxBytes = wasm.export_pptx_bytes(snapLang, snapTheme);
			const blob = new Blob([pptxBytes], {
				type: "application/vnd.openxmlformats-officedocument.presentationml.presentation",
			});
			triggerDownload(blob, `${baseName}.pptx`);
		} else {
			wasm.validate_raster_export(snapW, snapH);
			const svgText = wasm.export_standalone_svg(snapLang, snapTheme, snapW, snapH);
			const ext = snapFormat === "jpeg" ? "jpg" : snapFormat;
			const blob = await rasterizeSvgToBlob(svgText, snapW, snapH, snapFormat);
			triggerDownload(blob, `${baseName}-${snapW}x${snapH}.${ext}`);
		}
		closeAllPopovers(false);
	} catch (err) {
		const msg = err instanceof Error ? err.message : String(err);
		dom.exportErrorMsg.textContent = msg;
		dom.exportErrorMsg.hidden = false;
	} finally {
		state.exportInProgress = false;
		dom.btnDownloadNow.disabled = false;
		dom.btnDownloadNow.removeAttribute("aria-busy");
		updateDownloadCtaText();
	}
}

function initResponsiveDisclosure() {
	if (typeof window.matchMedia !== "function") return;
	const narrowMq = window.matchMedia("(max-width: 640px)");
	const syncOpen = () => {
		if (!state.userToggledDisclosure) {
			dom.refDisclosure.open = narrowMq.matches;
		}
	};
	syncOpen();
	narrowMq.addEventListener("change", syncOpen);
	dom.refDisclosure.querySelector("summary")?.addEventListener("click", () => {
		state.userToggledDisclosure = true;
	});
}

function wireEvents() {
	// Popover triggers
	dom.btnThemeMenu.addEventListener("click", (ev) => {
		ev.stopPropagation();
		togglePopover("theme");
	});
	dom.btnLangMenu.addEventListener("click", (ev) => {
		ev.stopPropagation();
		togglePopover("lang");
	});
	dom.btnExportMenu.addEventListener("click", (ev) => {
		ev.stopPropagation();
		togglePopover("export");
	});

	for (const pop of [dom.popoverTheme, dom.popoverLang, dom.popoverExport]) {
		pop.addEventListener("click", (ev) => ev.stopPropagation());
	}

	// Theme selection (explicit user action -> persist to localStorage)
	for (const item of dom.themeItems) {
		item.addEventListener("click", () => {
			applyThemeChoice(item.getAttribute("data-theme-choice"), true);
			closeAllPopovers(true);
		});
	}

	// Language selection (explicit user action -> persist to localStorage)
	for (const item of dom.langItems) {
		item.addEventListener("click", () => {
			const nextLang = item.getAttribute("data-lang-choice");
			if (SUPPORTED_LANGS.includes(nextLang)) {
				state.lang = nextLang;
				try {
					window.localStorage.setItem(STORAGE_KEY_LANG, nextLang);
				} catch (_) {
					// Ignore blocked storage
				}
				applyUiStrings();
				void refreshDiagramPreview();
			}
			closeAllPopovers(true);
		});
	}

	// Export format pills
	for (const pill of dom.fmtPills) {
		pill.addEventListener("click", () => {
			state.format = pill.getAttribute("data-fmt");
			syncExportControls();
		});
	}

	// Export preset pills
	for (const pill of dom.presetPills) {
		pill.addEventListener("click", () => {
			const val = pill.getAttribute("data-preset");
			state.preset = val;
			if (val !== "custom") {
				const [w, h] = val.split("x").map(Number);
				setDimensions(w, h);
			} else {
				syncExportControls();
				dom.inputWidth.focus();
			}
		});
	}

	dom.inputWidth.addEventListener("change", () => {
		const w = Math.max(64, Math.min(16384, Math.round(Number(dom.inputWidth.value) || 1920)));
		const h = state.lockRatio ? Math.max(64, Math.round((w * 9) / 16)) : state.height;
		state.preset = "custom";
		setDimensions(w, h);
	});

	dom.inputHeight.addEventListener("change", () => {
		const h = Math.max(64, Math.min(16384, Math.round(Number(dom.inputHeight.value) || 1080)));
		const w = state.lockRatio ? Math.max(64, Math.round((h * 16) / 9)) : state.width;
		state.preset = "custom";
		setDimensions(w, h);
	});

	dom.btnLockRatio.addEventListener("click", () => {
		state.lockRatio = !state.lockRatio;
		if (state.lockRatio) {
			setDimensions(state.width, Math.round((state.width * 9) / 16));
		} else {
			syncExportControls();
		}
	});

	dom.btnDownloadNow.addEventListener("click", () => {
		void handleExport();
	});

	for (const pill of dom.printPills) {
		pill.addEventListener("click", () => {
			state.printMode = pill.getAttribute("data-print-choice") === "mono" ? "mono" : "color";
			syncExportControls();
		});
	}

	dom.btnPrintNow.addEventListener("click", () => {
		closeAllPopovers(false);
		window.print();
	});

	// Zoom controls (0px drift inside fixed 16:9 viewport) + Ctrl/Cmd wheel zoom + click-drag pan
	dom.btnZoomOut.addEventListener("click", () => applyZoom(state.zoomPercent - 25));
	dom.btnZoomIn.addEventListener("click", () => applyZoom(state.zoomPercent + 25));
	dom.btnZoomReset.addEventListener("click", () => applyZoom(100));

	dom.viewport.addEventListener(
		"wheel",
		(ev) => {
			if (!ev.ctrlKey && !ev.metaKey) return;
			ev.preventDefault();
			const delta = ev.deltaY < 0 ? 15 : -15;
			applyZoom(state.zoomPercent + delta);
		},
		{ passive: false },
	);

	let panState = null;
	dom.viewport.addEventListener("pointerdown", (ev) => {
		if (state.zoomPercent <= 100 || ev.button !== 0) return;
		if (ev.target.closest?.(".rmccs-candidate, .rmccs-node, .rmccs-edge")) return;
		panState = {
			pointerId: ev.pointerId,
			startX: ev.clientX,
			startY: ev.clientY,
			scrollLeft: dom.viewport.scrollLeft,
			scrollTop: dom.viewport.scrollTop,
		};
		dom.viewport.classList.add("is-panning");
		dom.viewport.setPointerCapture(ev.pointerId);
	});
	dom.viewport.addEventListener("pointermove", (ev) => {
		if (!panState || ev.pointerId !== panState.pointerId) return;
		dom.viewport.scrollLeft = panState.scrollLeft - (ev.clientX - panState.startX);
		dom.viewport.scrollTop = panState.scrollTop - (ev.clientY - panState.startY);
	});
	const endPan = (ev) => {
		if (!panState || ev.pointerId !== panState.pointerId) return;
		dom.viewport.classList.remove("is-panning");
		panState = null;
	};
	dom.viewport.addEventListener("pointerup", endPan);
	dom.viewport.addEventListener("pointercancel", endPan);

	// Detail strip actions: reverse Shift+Tab bridge, Copy code, and Close with focus restoration
	dom.inspDocLink.addEventListener("keydown", (ev) => {
		if (ev.key === "Tab" && ev.shiftKey && state.inspectorSource === "svg" && state.selectedContainerId) {
			const svgCand = dom.stage.querySelector(
				`.rmccs-candidate[data-container-id="${CSS.escape(state.selectedContainerId)}"]`,
			);
			if (svgCand) {
				ev.preventDefault();
				svgCand.focus({ preventScroll: true });
			}
		}
	});

	dom.btnCopyCode.addEventListener("click", async () => {
		const item = state.selectedContainerId ? state.containerMap.get(state.selectedContainerId) : null;
		if (!item) return;
		try {
			await navigator.clipboard.writeText(item.code);
			const ui = currentUi();
			dom.btnCopyCode.textContent = ui ? ui.copied : "Copied ✓";
			if (state.copyTimer) clearTimeout(state.copyTimer);
			state.copyTimer = setTimeout(() => {
				state.copyTimer = null;
				const curUi = currentUi();
				dom.btnCopyCode.textContent = curUi ? curUi.copy : "Copy";
			}, 1600);
		} catch (_) {
			// Ignore clipboard permission denial
		}
	});

	dom.btnCloseInspector.addEventListener("click", () => closeInspector(true));

	dom.viewport.addEventListener("click", (ev) => {
		if (!ev.target.closest?.(".rmccs-candidate, .rmccs-node, .rmccs-edge, #grp-references-group > text")) {
			if (!dom.inspectorSheet.hidden || state.pinnedSubtree) {
				closeInspector(false);
			}
		}
	});

	document.addEventListener("click", () => {
		if (state.openPopover) closeAllPopovers(false);
	});

	document.addEventListener("keydown", (ev) => {
		if (ev.key === "Escape") {
			if (state.openPopover) {
				ev.preventDefault();
				closeAllPopovers(true);
			} else if (!dom.inspectorSheet.hidden || state.pinnedSubtree) {
				ev.preventDefault();
				closeInspector(true);
			}
		}
	});

	window.addEventListener("hashchange", () => {
		const hashId = parseUrlHashContainer();
		if (hashId && state.containerMap.has(hashId)) {
			selectContainer(hashId, "svg", false, false);
		} else if (!hashId && !dom.inspectorSheet.hidden) {
			closeInspector(false);
		}
	});
}

async function boot() {
	initResponsiveDisclosure();
	initStoredTheme();
	wireEvents();

	const [dataResp, webpOk] = await Promise.all([
		fetch("./assets/data.json"),
		probeWebpSupport(),
	]);

	if (!webpOk && dom.pillWebp) {
		dom.pillWebp.hidden = true;
	}

	if (dataResp.ok) {
		state.appData = await dataResp.json();
		const brandTag = document.querySelector(".brand-tag");
		if (brandTag && state.appData.version) {
			brandTag.textContent = state.appData.version;
		}
		state.containerMap.clear();
		for (const c of state.appData.containers || []) {
			state.containerMap.set(c.id, c);
		}
		applyUiStrings();

		// Honor initial URL #container-id deep link once metadata is ready
		const initialHashId = parseUrlHashContainer();
		if (initialHashId && state.containerMap.has(initialHashId)) {
			selectContainer(initialHashId, "svg", false, false);
		} else {
			syncDiagramSelectionAndRoute();
		}
	}
}

void boot();
