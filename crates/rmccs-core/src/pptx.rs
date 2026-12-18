//! Zero-dependency Office Open XML (`.pptx`, ECMA-376) Widescreen 16:9 presentation generator.
//!
//! Converts a [`DiagramScene`] directly into native, editable `PowerPoint` `DrawingML` vector shapes,
//! connectors with arrowheads, and multi-run syntax-highlighted text boxes (`1px = 6350 EMUs`,
//! `1920 × 1080` -> `12,192,000 × 6,858,000` EMUs).

use std::fmt::Write as _;

use crate::{palette::ThemePalette, scene::DiagramScene, svg::xml_escape};

const EMU_PER_PX: f64 = 6350.0;
#[cfg(test)]
const SLIDE_W_EMU: i64 = 1920 * 6350; // 12,192,000
#[cfg(test)]
const SLIDE_H_EMU: i64 = 1080 * 6350; //  6,858,000

#[inline]
#[allow(clippy::cast_possible_truncation)]
fn px_to_emu(px: f64) -> i64 {
	(px * EMU_PER_PX).round() as i64
}

/// Encodes `scene` as a complete, standalone `.pptx` binary archive (editable in `PowerPoint`, `LibreOffice` Impress,
/// Keynote, and Google Slides).
#[must_use]
pub fn encode_pptx(scene: &DiagramScene) -> Vec<u8> {
	let slide_xml = build_slide_xml(scene);

	let mut zip = StoreZipWriter::new();
	zip.add_file("[Content_Types].xml", CONTENT_TYPES_XML.as_bytes());
	zip.add_file("_rels/.rels", ROOT_RELS_XML.as_bytes());
	zip.add_file("ppt/presentation.xml", PRESENTATION_XML.as_bytes());
	zip.add_file("ppt/_rels/presentation.xml.rels", PRESENTATION_RELS_XML.as_bytes());
	zip.add_file("ppt/theme/theme1.xml", THEME1_XML.as_bytes());
	zip.add_file("ppt/slideMasters/slideMaster1.xml", SLIDE_MASTER_XML.as_bytes());
	zip.add_file("ppt/slideMasters/_rels/slideMaster1.xml.rels", SLIDE_MASTER_RELS_XML.as_bytes());
	zip.add_file("ppt/slideLayouts/slideLayout1.xml", SLIDE_LAYOUT_XML.as_bytes());
	zip.add_file("ppt/slideLayouts/_rels/slideLayout1.xml.rels", SLIDE_LAYOUT_RELS_XML.as_bytes());
	zip.add_file("ppt/slides/slide1.xml", slide_xml.as_bytes());
	zip.add_file("ppt/slides/_rels/slide1.xml.rels", SLIDE1_RELS_XML.as_bytes());
	zip.finish()
}

#[allow(clippy::too_many_lines)]
fn build_slide_xml(scene: &DiagramScene) -> String {
	let pal = scene.theme.palette();
	let bg_hex = ThemePalette::hex6_upper(pal.surface);
	let node_fill_hex = ThemePalette::hex6_upper(pal.node_fill);
	let text_hex = ThemePalette::hex6_upper(pal.text);
	let sec_hex = ThemePalette::hex6_upper(pal.secondary);
	let bnd_hex = ThemePalette::hex6_upper(pal.boundary);
	let star_hex = ThemePalette::hex6_upper(pal.header_star);

	let mut xml = String::with_capacity(49_152);
	let _ = write!(
		xml,
		"<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
<p:sld xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" \
xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\" \
xmlns:p=\"http://schemas.openxmlformats.org/presentationml/2006/main\">\
<p:cSld><p:bg><p:bgPr><a:solidFill><a:srgbClr val=\"{bg_hex}\"/></a:solidFill><a:effectLst/></p:bgPr></p:bg>\
<p:spTree>\
<p:nvGrpSpPr><p:cNvPr id=\"1\" name=\"\"/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr>\
<p:grpSpPr><a:xfrm><a:off x=\"0\" y=\"0\"/><a:ext cx=\"0\" cy=\"0\"/><a:chOff x=\"0\" y=\"0\"/><a:chExt cx=\"0\" cy=\"0\"/></a:xfrm></p:grpSpPr>"
	);

	let mut next_id: u32 = 2;
	let mut alloc_id = || {
		let id = next_id;
		next_id += 1;
		id
	};

	// Header title + star + subtitle + version + divider line
	emit_textbox(
		&mut xml,
		alloc_id(),
		"HeaderTitle",
		(36.0, 16.0, 1300.0, 44.0),
		"l",
		&[
			("✦  ", &star_hex, 1600, true, false),
			(scene.title, &text_hex, 1900, true, false),
			("   ", &sec_hex, 1100, false, false),
			(scene.subtitle, &sec_hex, 1100, false, false),
		],
	);
	emit_textbox(
		&mut xml,
		alloc_id(),
		"HeaderVersion",
		(1440.0, 20.0, 444.0, 36.0),
		"r",
		&[(scene.version_badge, &sec_hex, 1050, true, true)],
	);
	emit_line_segment(
		&mut xml,
		alloc_id(),
		"HeaderRule",
		(36.0, 68.0),
		(1884.0, 68.0),
		&bnd_hex,
		9525,
		false,
		false,
	);

	// Footnotes (2x2) — 1000 centipoints (10pt) matching enlarged 14.6px SVG footnotes
	for fnb in &scene.footnotes {
		let combined = format!("{}\n  {}", fnb.lines[0], fnb.lines[1]);
		emit_multiline_textbox(
			&mut xml,
			alloc_id(),
			fnb.id,
			(fnb.x, fnb.y, fnb.w, fnb.h),
			&combined,
			&sec_hex,
			1000,
		);
	}

	// Dashed group rectangles
	for grp in &scene.groups {
		let stroke_hex = ThemePalette::hex6_upper(pal.color(grp.role));
		emit_rect_shape(
			&mut xml,
			alloc_id(),
			grp.id,
			(grp.x, grp.y, grp.w, grp.h),
			None,
			&stroke_hex,
			12700,
			true,
			None,
			&text_hex,
		);
		if let Some(cap) = grp.caption {
			emit_textbox(
				&mut xml,
				alloc_id(),
				"GroupCaption",
				(grp.x + 10.0, grp.y + 4.0, grp.w - 20.0, 24.0),
				"l",
				&[(cap, &sec_hex, 950, true, false)],
			);
		}
	}

	let (dx1, dy, dx2) = scene.thread_divider;
	emit_line_segment(
		&mut xml,
		alloc_id(),
		"ThreadDivider",
		(dx1, dy),
		(dx2, dy),
		&bnd_hex,
		9525,
		true,
		false,
	);

	// Directed edges (polylines emitted as crisp connected segments, final segment carries triangle arrowhead)
	for edge in &scene.edges {
		let stroke_hex = ThemePalette::hex6_upper(pal.color(edge.role));
		if edge.points.len() >= 2 {
			let seg_count = edge.points.len() - 1;
			for s in 0..seg_count {
				let is_last = s + 1 == seg_count;
				emit_line_segment(
					&mut xml,
					alloc_id(),
					edge.id,
					edge.points[s],
					edge.points[s + 1],
					&stroke_hex,
					15875,
					edge.dashed,
					is_last,
				);
			}
		}
		if let Some(lbl) = &edge.label {
			let lbl_hex = ThemePalette::hex6_upper(pal.color(lbl.role));
			let mut runs: Vec<(&str, String, u32, bool, bool)> = vec![(lbl.text, lbl_hex, 1050, true, true)];
			if let Some(fn_m) = lbl.footnote {
				runs.push((" ", sec_hex.clone(), 850, false, false));
				runs.push((fn_m, sec_hex.clone(), 850, false, false));
			}
			let borrowed: Vec<(&str, &str, u32, bool, bool)> = runs.iter().map(|(t, c, sz, b, m)| (*t, c.as_str(), *sz, *b, *m)).collect();
			emit_textbox(
				&mut xml,
				alloc_id(),
				"EdgeLabel",
				(lbl.x - 2.0, lbl.y - 18.0, 250.0, 26.0),
				"l",
				&borrowed,
			);
		}
	}

	// Decision nodes
	for node in &scene.nodes {
		let border_hex = ThemePalette::hex6_upper(pal.color(node.role));
		emit_rect_shape(
			&mut xml,
			alloc_id(),
			node.id,
			(node.x, node.y, node.w, node.h),
			Some(&node_fill_hex),
			&border_hex,
			15875,
			false,
			Some(node.label),
			&text_hex,
		);
	}

	// Container candidates (multi-run syntax highlighted)
	for cand in &scene.containers {
		let mut owned_runs: Vec<(&str, String, u32, bool, bool)> = Vec::with_capacity(cand.tokens.len() + 3);
		for tok in cand.tokens {
			owned_runs.push((tok.text, ThemePalette::hex6_upper(pal.color(tok.role)), 1300, true, true));
		}
		if let Some(comp) = cand.companion {
			owned_runs.push(("  ", sec_hex.clone(), 950, false, true));
			owned_runs.push((comp, sec_hex.clone(), 950, false, true));
		}
		if let Some(fn_m) = cand.footnote {
			owned_runs.push((" ", sec_hex.clone(), 850, false, false));
			owned_runs.push((fn_m, sec_hex.clone(), 850, false, false));
		}
		let borrowed: Vec<(&str, &str, u32, bool, bool)> =
			owned_runs.iter().map(|(t, c, sz, b, m)| (*t, c.as_str(), *sz, *b, *m)).collect();
		emit_textbox(
			&mut xml,
			alloc_id(),
			cand.id,
			(cand.x - 4.0, cand.cy - 16.0, 386.0, 32.0),
			"l",
			&borrowed,
		);
	}

	// Footer
	emit_textbox(
		&mut xml,
		alloc_id(),
		"FooterLeft",
		(36.0, 1034.0, 900.0, 28.0),
		"l",
		&[(scene.footer_left, &sec_hex, 900, false, false)],
	);
	emit_textbox(
		&mut xml,
		alloc_id(),
		"FooterRight",
		(1184.0, 1034.0, 700.0, 28.0),
		"r",
		&[(scene.footer_right, &sec_hex, 900, false, true)],
	);

	xml.push_str("</p:spTree></p:cSld><p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr></p:sld>");
	xml
}

#[allow(clippy::too_many_arguments)]
fn emit_rect_shape(
	xml: &mut String,
	id: u32,
	name: &str,
	rect: (f64, f64, f64, f64),
	fill_hex: Option<&str>,
	stroke_hex: &str,
	stroke_w_emu: i64,
	dashed: bool,
	label: Option<&str>,
	text_hex: &str,
) {
	let (x, y, w, h) = (px_to_emu(rect.0), px_to_emu(rect.1), px_to_emu(rect.2), px_to_emu(rect.3));
	let fill_xml = match fill_hex {
		Some(fh) => format!("<a:solidFill><a:srgbClr val=\"{fh}\"/></a:solidFill>"),
		None => String::from("<a:noFill/>"),
	};
	let dash_xml = if dashed { "<a:prstDash val=\"dash\"/>" } else { "" };

	let _ = write!(
		xml,
		"<p:sp><p:nvSpPr><p:cNvPr id=\"{id}\" name=\"{}\"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr>\
<p:spPr><a:xfrm><a:off x=\"{x}\" y=\"{y}\"/><a:ext cx=\"{w}\" cy=\"{h}\"/></a:xfrm>\
<a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom>{fill_xml}\
<a:ln w=\"{stroke_w_emu}\"><a:solidFill><a:srgbClr val=\"{stroke_hex}\"/></a:solidFill>{dash_xml}</a:ln></p:spPr>",
		xml_escape(name)
	);

	if let Some(txt) = label {
		let _ = write!(
			xml,
			"<p:txBody><a:bodyPr anchor=\"ctr\" lIns=\"25400\" rIns=\"25400\" tIns=\"12700\" bIns=\"12700\"/>\
<a:lstStyle/><a:p><a:pPr algn=\"ctr\"/><a:r><a:rPr lang=\"en-US\" sz=\"1250\" b=\"1\">\
<a:solidFill><a:srgbClr val=\"{text_hex}\"/></a:solidFill>\
<a:latin typeface=\"Segoe UI\"/><a:ea typeface=\"Noto Sans JP\"/></a:rPr>\
<a:t>{}</a:t></a:r></a:p></p:txBody>",
			xml_escape(txt)
		);
	} else {
		xml.push_str("<p:txBody><a:bodyPr/><a:lstStyle/><a:p/></p:txBody>");
	}
	xml.push_str("</p:sp>");
}

fn emit_textbox(xml: &mut String, id: u32, name: &str, rect: (f64, f64, f64, f64), align: &str, runs: &[(&str, &str, u32, bool, bool)]) {
	let (x, y, w, h) = (px_to_emu(rect.0), px_to_emu(rect.1), px_to_emu(rect.2), px_to_emu(rect.3));
	let _ = write!(
		xml,
		"<p:sp><p:nvSpPr><p:cNvPr id=\"{id}\" name=\"{}\"/><p:cNvSpPr txBox=\"1\"/><p:nvPr/></p:nvSpPr>\
<p:spPr><a:xfrm><a:off x=\"{x}\" y=\"{y}\"/><a:ext cx=\"{w}\" cy=\"{h}\"/></a:xfrm>\
<a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom><a:noFill/></p:spPr>\
<p:txBody><a:bodyPr wrap=\"none\" anchor=\"ctr\" lIns=\"0\" rIns=\"0\" tIns=\"0\" bIns=\"0\"/><a:lstStyle/><a:p><a:pPr algn=\"{align}\"/>",
		xml_escape(name)
	);
	for &(text, hex, sz_hundredths, bold, mono) in runs {
		let b_attr = if bold { " b=\"1\"" } else { "" };
		let font = if mono { "Consolas" } else { "Segoe UI" };
		let _ = write!(
			xml,
			"<a:r><a:rPr lang=\"en-US\" sz=\"{sz_hundredths}\"{b_attr}><a:solidFill><a:srgbClr val=\"{hex}\"/></a:solidFill>\
<a:latin typeface=\"{font}\"/><a:ea typeface=\"Noto Sans JP\"/></a:rPr><a:t>{}</a:t></a:r>",
			xml_escape(text)
		);
	}
	xml.push_str("</a:p></p:txBody></p:sp>");
}

fn emit_multiline_textbox(xml: &mut String, id: u32, name: &str, rect: (f64, f64, f64, f64), text: &str, hex: &str, sz_hundredths: u32) {
	let (x, y, w, h) = (px_to_emu(rect.0), px_to_emu(rect.1), px_to_emu(rect.2), px_to_emu(rect.3));
	let _ = write!(
		xml,
		"<p:sp><p:nvSpPr><p:cNvPr id=\"{id}\" name=\"{}\"/><p:cNvSpPr txBox=\"1\"/><p:nvPr/></p:nvSpPr>\
<p:spPr><a:xfrm><a:off x=\"{x}\" y=\"{y}\"/><a:ext cx=\"{w}\" cy=\"{h}\"/></a:xfrm>\
<a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom><a:noFill/></p:spPr>\
<p:txBody><a:bodyPr wrap=\"square\" anchor=\"t\" lIns=\"0\" rIns=\"0\" tIns=\"0\" bIns=\"0\"/><a:lstStyle/>",
		xml_escape(name)
	);
	for line in text.lines() {
		let _ = write!(
			xml,
			"<a:p><a:pPr algn=\"l\"/><a:r><a:rPr lang=\"en-US\" sz=\"{sz_hundredths}\"><a:solidFill><a:srgbClr val=\"{hex}\"/></a:solidFill>\
<a:latin typeface=\"Segoe UI\"/><a:ea typeface=\"Noto Sans JP\"/></a:rPr><a:t>{}</a:t></a:r></a:p>",
			xml_escape(line)
		);
	}
	xml.push_str("</p:txBody></p:sp>");
}

#[allow(clippy::too_many_arguments)]
fn emit_line_segment(
	xml: &mut String,
	id: u32,
	name: &str,
	p0: (f64, f64),
	p1: (f64, f64),
	stroke_hex: &str,
	stroke_w_emu: i64,
	dashed: bool,
	arrow_end: bool,
) {
	let x0 = px_to_emu(p0.0);
	let y0 = px_to_emu(p0.1);
	let x1 = px_to_emu(p1.0);
	let y1 = px_to_emu(p1.1);

	let off_x = x0.min(x1);
	let off_y = y0.min(y1);
	let span_w = (x1 - x0).abs();
	let span_h = (y1 - y0).abs();
	let flip_h = if x1 < x0 { " flipH=\"1\"" } else { "" };
	let flip_v = if y1 < y0 { " flipV=\"1\"" } else { "" };
	let dash_xml = if dashed { "<a:prstDash val=\"dash\"/>" } else { "" };
	let tail_xml = if arrow_end {
		"<a:tailEnd type=\"triangle\" w=\"med\" len=\"med\"/>"
	} else {
		""
	};

	let _ = write!(
		xml,
		"<p:cxnSp><p:nvCxnSpPr><p:cNvPr id=\"{id}\" name=\"{}\"/><p:cNvCxnSpPr/><p:nvPr/></p:nvCxnSpPr>\
<p:spPr><a:xfrm{flip_h}{flip_v}><a:off x=\"{off_x}\" y=\"{off_y}\"/><a:ext cx=\"{span_w}\" cy=\"{span_h}\"/></a:xfrm>\
<a:prstGeom prst=\"line\"><a:avLst/></a:prstGeom>\
<a:ln w=\"{stroke_w_emu}\"><a:solidFill><a:srgbClr val=\"{stroke_hex}\"/></a:solidFill>{dash_xml}{tail_xml}</a:ln></p:spPr></p:cxnSp>",
		xml_escape(name)
	);
}

// ============================================================================
// Minimal zero-dependency ZIP archive writer (`STORE` method 0 + IEEE CRC-32)
// ============================================================================

struct ZipEntryMeta {
	name: Vec<u8>,
	crc32: u32,
	size: u32,
	local_header_offset: u32,
}

struct StoreZipWriter {
	buf: Vec<u8>,
	entries: Vec<ZipEntryMeta>,
}

impl StoreZipWriter {
	fn new() -> Self {
		Self {
			buf: Vec::with_capacity(65_536),
			entries: Vec::with_capacity(12),
		}
	}

	#[allow(clippy::cast_possible_truncation)]
	fn add_file(&mut self, name: &str, data: &[u8]) {
		let offset = self.buf.len() as u32;
		let crc = crc32_ieee(data);
		let size = data.len() as u32;
		let name_bytes = name.as_bytes();
		let name_len = name_bytes.len() as u16;

		// Local file header (`PK\x03\x04`)
		self.buf.extend_from_slice(&0x0403_4b50_u32.to_le_bytes());
		self.buf.extend_from_slice(&20_u16.to_le_bytes()); // version needed (2.0)
		self.buf.extend_from_slice(&0x0800_u16.to_le_bytes()); // UTF-8 filename flag
		self.buf.extend_from_slice(&0_u16.to_le_bytes()); // compression = 0 (STORE)
		self.buf.extend_from_slice(&0_u16.to_le_bytes()); // mod time
		self.buf.extend_from_slice(&0x5992_u16.to_le_bytes()); // mod date (2026-12-18)
		self.buf.extend_from_slice(&crc.to_le_bytes());
		self.buf.extend_from_slice(&size.to_le_bytes()); // compressed size
		self.buf.extend_from_slice(&size.to_le_bytes()); // uncompressed size
		self.buf.extend_from_slice(&name_len.to_le_bytes());
		self.buf.extend_from_slice(&0_u16.to_le_bytes()); // extra len
		self.buf.extend_from_slice(name_bytes);
		self.buf.extend_from_slice(data);

		self.entries.push(ZipEntryMeta {
			name: name_bytes.to_vec(),
			crc32: crc,
			size,
			local_header_offset: offset,
		});
	}

	#[allow(clippy::cast_possible_truncation)]
	fn finish(mut self) -> Vec<u8> {
		let cd_offset = self.buf.len() as u32;
		for entry in &self.entries {
			let name_len = entry.name.len() as u16;
			// Central directory header (`PK\x01\x02`)
			self.buf.extend_from_slice(&0x0201_4b50_u32.to_le_bytes());
			self.buf.extend_from_slice(&20_u16.to_le_bytes()); // version made by
			self.buf.extend_from_slice(&20_u16.to_le_bytes()); // version needed
			self.buf.extend_from_slice(&0x0800_u16.to_le_bytes()); // UTF-8 flag
			self.buf.extend_from_slice(&0_u16.to_le_bytes()); // STORE
			self.buf.extend_from_slice(&0_u16.to_le_bytes()); // mod time
			self.buf.extend_from_slice(&0x5992_u16.to_le_bytes()); // mod date
			self.buf.extend_from_slice(&entry.crc32.to_le_bytes());
			self.buf.extend_from_slice(&entry.size.to_le_bytes());
			self.buf.extend_from_slice(&entry.size.to_le_bytes());
			self.buf.extend_from_slice(&name_len.to_le_bytes());
			self.buf.extend_from_slice(&0_u16.to_le_bytes()); // extra len
			self.buf.extend_from_slice(&0_u16.to_le_bytes()); // comment len
			self.buf.extend_from_slice(&0_u16.to_le_bytes()); // disk number
			self.buf.extend_from_slice(&0_u16.to_le_bytes()); // internal attrs
			self.buf.extend_from_slice(&0_u32.to_le_bytes()); // external attrs
			self.buf.extend_from_slice(&entry.local_header_offset.to_le_bytes());
			self.buf.extend_from_slice(&entry.name);
		}
		let cd_size = (self.buf.len() as u32) - cd_offset;
		let count = self.entries.len() as u16;

		// End of central directory (`PK\x05\x06`)
		self.buf.extend_from_slice(&0x0605_4b50_u32.to_le_bytes());
		self.buf.extend_from_slice(&0_u16.to_le_bytes());
		self.buf.extend_from_slice(&0_u16.to_le_bytes());
		self.buf.extend_from_slice(&count.to_le_bytes());
		self.buf.extend_from_slice(&count.to_le_bytes());
		self.buf.extend_from_slice(&cd_size.to_le_bytes());
		self.buf.extend_from_slice(&cd_offset.to_le_bytes());
		self.buf.extend_from_slice(&0_u16.to_le_bytes());
		self.buf
	}
}

fn crc32_ieee(bytes: &[u8]) -> u32 {
	let mut crc = 0xFFFF_FFFF_u32;
	for &b in bytes {
		crc ^= u32::from(b);
		for _ in 0..8 {
			let mask = (crc & 1).wrapping_neg();
			crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
		}
	}
	!crc
}

// Static OOXML boilerplate files for a valid 1-slide Widescreen 16:9 `.pptx`
const CONTENT_TYPES_XML: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">\
<Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>\
<Default Extension=\"xml\" ContentType=\"application/xml\"/>\
<Override PartName=\"/ppt/presentation.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.presentationml.presentation.main+xml\"/>\
<Override PartName=\"/ppt/slideMasters/slideMaster1.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.presentationml.slideMaster+xml\"/>\
<Override PartName=\"/ppt/slideLayouts/slideLayout1.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.presentationml.slideLayout+xml\"/>\
<Override PartName=\"/ppt/theme/theme1.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.theme+xml\"/>\
<Override PartName=\"/ppt/slides/slide1.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.presentationml.slide+xml\"/>\
</Types>";

const ROOT_RELS_XML: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\
<Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"ppt/presentation.xml\"/>\
</Relationships>";

// Note: 12192000 x 6858000 EMUs == SLIDE_W_EMU x SLIDE_H_EMU
const PRESENTATION_XML: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
<p:presentation xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" \
xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\" \
xmlns:p=\"http://schemas.openxmlformats.org/presentationml/2006/main\">\
<p:sldMasterIdLst><p:sldMasterId id=\"2147483648\" r:id=\"rId1\"/></p:sldMasterIdLst>\
<p:sldIdLst><p:sldId id=\"256\" r:id=\"rId2\"/></p:sldIdLst>\
<p:sldSz cx=\"12192000\" cy=\"6858000\" type=\"screen16x9\"/>\
<p:notesSz cx=\"6858000\" cy=\"9144000\"/>\
</p:presentation>";

const PRESENTATION_RELS_XML: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\
<Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideMaster\" Target=\"slideMasters/slideMaster1.xml\"/>\
<Relationship Id=\"rId2\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/slide\" Target=\"slides/slide1.xml\"/>\
<Relationship Id=\"rId3\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/theme\" Target=\"theme/theme1.xml\"/>\
</Relationships>";

const SLIDE_MASTER_XML: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
<p:sldMaster xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" \
xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\" \
xmlns:p=\"http://schemas.openxmlformats.org/presentationml/2006/main\">\
<p:cSld><p:spTree>\
<p:nvGrpSpPr><p:cNvPr id=\"1\" name=\"\"/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr>\
<p:grpSpPr><a:xfrm><a:off x=\"0\" y=\"0\"/><a:ext cx=\"0\" cy=\"0\"/><a:chOff x=\"0\" y=\"0\"/><a:chExt cx=\"0\" cy=\"0\"/></a:xfrm></p:grpSpPr>\
</p:spTree></p:cSld>\
<p:clrMap bg1=\"lt1\" tx1=\"dk1\" bg2=\"lt2\" tx2=\"dk2\" accent1=\"accent1\" accent2=\"accent2\" accent3=\"accent3\" accent4=\"accent4\" accent5=\"accent5\" accent6=\"accent6\" hlink=\"hlink\" folHlink=\"folHlink\"/>\
<p:sldLayoutIdLst><p:sldLayoutId id=\"2147483649\" r:id=\"rId1\"/></p:sldLayoutIdLst>\
</p:sldMaster>";

const SLIDE_MASTER_RELS_XML: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\
<Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideLayout\" Target=\"../slideLayouts/slideLayout1.xml\"/>\
<Relationship Id=\"rId2\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/theme\" Target=\"../theme/theme1.xml\"/>\
</Relationships>";

const SLIDE_LAYOUT_XML: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
<p:sldLayout xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" \
xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\" \
xmlns:p=\"http://schemas.openxmlformats.org/presentationml/2006/main\" type=\"blank\" preserve=\"1\">\
<p:cSld name=\"Blank\"><p:spTree>\
<p:nvGrpSpPr><p:cNvPr id=\"1\" name=\"\"/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr>\
<p:grpSpPr><a:xfrm><a:off x=\"0\" y=\"0\"/><a:ext cx=\"0\" cy=\"0\"/><a:chOff x=\"0\" y=\"0\"/><a:chExt cx=\"0\" cy=\"0\"/></a:xfrm></p:grpSpPr>\
</p:spTree></p:cSld><p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr>\
</p:sldLayout>";

const SLIDE_LAYOUT_RELS_XML: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\
<Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideMaster\" Target=\"../slideMasters/slideMaster1.xml\"/>\
</Relationships>";

const SLIDE1_RELS_XML: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\
<Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideLayout\" Target=\"../slideLayouts/slideLayout1.xml\"/>\
</Relationships>";

const THEME1_XML: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
<a:theme xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" name=\"UNArtDesign\">\
<a:themeElements>\
<a:clrScheme name=\"UNArtDesign\">\
<a:dk1><a:srgbClr val=\"0B1020\"/></a:dk1><a:lt1><a:srgbClr val=\"FFF6E7\"/></a:lt1>\
<a:dk2><a:srgbClr val=\"161B33\"/></a:dk2><a:lt2><a:srgbClr val=\"FFF5E4\"/></a:lt2>\
<a:accent1><a:srgbClr val=\"ACDF86\"/></a:accent1><a:accent2><a:srgbClr val=\"F3AD72\"/></a:accent2>\
<a:accent3><a:srgbClr val=\"FFCF39\"/></a:accent3><a:accent4><a:srgbClr val=\"8EBDFF\"/></a:accent4>\
<a:accent5><a:srgbClr val=\"FF909F\"/></a:accent5><a:accent6><a:srgbClr val=\"69DFED\"/></a:accent6>\
<a:hlink><a:srgbClr val=\"69DFED\"/></a:hlink><a:folHlink><a:srgbClr val=\"C5ACFF\"/></a:folHlink>\
</a:clrScheme>\
<a:fontScheme name=\"UNArtDesign\">\
<a:majorFont><a:latin typeface=\"Segoe UI\"/><a:ea typeface=\"Noto Sans JP\"/><a:cs typeface=\"Segoe UI\"/></a:majorFont>\
<a:minorFont><a:latin typeface=\"Segoe UI\"/><a:ea typeface=\"Noto Sans JP\"/><a:cs typeface=\"Segoe UI\"/></a:minorFont>\
</a:fontScheme>\
<a:fmtScheme name=\"UNArtDesign\">\
<a:fillStyleLst><a:solidFill><a:schemeClr val=\"phClr\"/></a:solidFill></a:fillStyleLst>\
<a:lnStyleLst><a:ln w=\"9525\"><a:solidFill><a:schemeClr val=\"phClr\"/></a:solidFill></a:ln></a:lnStyleLst>\
<a:effectStyleLst><a:effectStyle><a:effectLst/></a:effectStyle></a:effectStyleLst>\
<a:bgFillStyleLst><a:solidFill><a:schemeClr val=\"phClr\"/></a:solidFill></a:bgFillStyleLst>\
</a:fmtScheme>\
</a:themeElements></a:theme>";

#[cfg(test)]
mod tests {
	use super::*;
	use crate::{i18n::Lang, palette::ThemeId};

	#[test]
	fn slide_dimensions_are_exact_16_by_9_emus() {
		assert_eq!(SLIDE_W_EMU, 12_192_000);
		assert_eq!(SLIDE_H_EMU, 6_858_000);
		let scene = DiagramScene::build(Lang::En, ThemeId::AnnularEclipse);
		let pptx = encode_pptx(&scene);
		assert_eq!(&pptx[0..4], b"PK\x03\x04");
		assert!(pptx.len() > 4000);
	}
}
