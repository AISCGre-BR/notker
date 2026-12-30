//! Sobreposição vetorial da hipótese do reconhecedor nas coordenadas da imagem.
//! O desenho não consulta a partitura de referência nem recompõe a página.
use crate::{
    Image, Recognition, System, Tradition, font::UNIT, image::encode_png, templates::templates,
};
use base64::{Engine, engine::general_purpose::STANDARD};
use std::{
    fmt::Write,
    hash::{DefaultHasher, Hash, Hasher},
};
use ttf_parser::{Face, GlyphId, OutlineBuilder};

#[derive(Default)]
struct Path(String);

impl OutlineBuilder for Path {
    fn move_to(&mut self, x: f32, y: f32) {
        let _ = write!(self.0, "M{x} {y}");
    }
    fn line_to(&mut self, x: f32, y: f32) {
        let _ = write!(self.0, "L{x} {y}");
    }
    fn quad_to(&mut self, x: f32, y: f32, a: f32, b: f32) {
        let _ = write!(self.0, "Q{x} {y} {a} {b}");
    }
    fn curve_to(&mut self, x: f32, y: f32, a: f32, b: f32, c: f32, d: f32) {
        let _ = write!(self.0, "C{x} {y} {a} {b} {c} {d}");
    }
    fn close(&mut self) {
        self.0.push('Z');
    }
}

fn glyph(
    out: &mut String,
    face: &Face<'_>,
    id: GlyphId,
    left: f32,
    width: f32,
    base: f32,
    scale: f32,
) {
    let mut path = Path::default();
    if let Some(b) = face.outline_glyph(id, &mut path) {
        let sx = width / f32::from(b.width());
        let x = left - f32::from(b.x_min) * sx;
        let _ = write!(
            out,
            r#"<path transform="translate({x:.3} {base:.3}) scale({sx:.6} -{scale:.6})" d="{}"/>"#,
            path.0
        );
    }
}

fn xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn draw(
    out: &mut String,
    system: &System,
    music: &Face<'_>,
    text: &Face<'_>,
    [gall, laon]: [&Face<'_>; 2],
) {
    let staff = &system.staff;
    let gap = staff.gap;
    let top = staff.top + 0.5;
    let scale = gap / 315.;
    out.push_str(r#"<g class="music">"#);
    if let Some(clef) = &system.clef
        && let Some(line) = clef.chars().last().and_then(|c| c.to_digit(10))
    {
        let y = top + (4. - line as f32) * gap;
        let is_c = clef.starts_with('c');
        let sign = if is_c { '\u{e00a}' } else { '\u{e039}' };
        let x = staff.left as f32;
        let w = if is_c { 166. } else { 322. } * scale;
        let _ = write!(out, "<g><title>Clave · {}</title>", xml(clef));
        if let Some(id) = music.glyph_index(sign) {
            glyph(out, music, id, x, w, y + gap / 2. + 67. * scale, scale);
        }
        if clef.contains('b')
            && let Some(id) = music.glyph_index('\u{e03b}')
        {
            let dy = if is_c { gap / 2. } else { -gap };
            glyph(
                out,
                music,
                id,
                x + w + gap * 0.24,
                166. * scale,
                y + dy + 67. * scale,
                scale,
            );
        }
        out.push_str("</g>");
    }
    for m in &system.marks {
        let x = m.left as f32;
        let w = m.right as f32 - x;
        let code = xml(&m.code);
        if let Some(hit) = &m.matched {
            let t = &templates()[hit.index];
            let base = top + (hit.center_y - 32) as f32 * gap / UNIT + 67. * scale;
            let _ = write!(
                out,
                r#"<g class="mark"><title>{code} · {} · semelhança {:.2}</title>"#,
                t.name, m.similarity
            );
            glyph(
                out,
                &crate::templates::faces()[t.font],
                t.id,
                x,
                w,
                base,
                scale,
            );
            for sign in &m.signs {
                use crate::rhythm::Sign;
                match sign {
                    Sign::Stroke {
                        x,
                        y,
                        width,
                        height,
                    } => {
                        let _ = write!(
                            out,
                            r#"<rect class="episema" x="{x}" y="{y}" width="{width}" height="{height}"/>"#
                        );
                    }
                    Sign::Dot(cx, cy) => {
                        let _ = write!(out, r#"<circle cx="{cx}" cy="{cy}" r="{}"/>"#, gap * 0.105);
                    }
                }
            }
            out.push_str("</g>");
        } else if m.is_clef() {
            let line = m.code.chars().last().and_then(|c| c.to_digit(10)).unwrap();
            let y = top + (4. - line as f32) * gap;
            let sign = if m.code.starts_with('c') {
                '\u{e00a}'
            } else {
                '\u{e039}'
            };
            let _ = write!(
                out,
                r#"<g class="clef-change"><title>Clave interna · {code} · semelhança {:.2}</title>"#,
                m.similarity
            );
            if let Some(id) = music.glyph_index(sign) {
                glyph(out, music, id, x, w, y + gap / 2. + 67. * scale, scale);
            }
            out.push_str("</g>");
        } else {
            let (a, h) = match m.code.as_str() {
                "," | ",?" => (-0.5, 1.),
                ";" => (0.5, 2.),
                _ => (0., 3.),
            };
            let sw = gap * 0.085;
            let y = top + a * gap;
            let height = h * gap;
            let _ = write!(out, "<g><title>Divisão · {code}</title>");
            let mut bar = |x: f32| {
                let _ = write!(
                    out,
                    r#"<rect x="{x}" y="{y}" width="{sw}" height="{height}"/>"#
                );
            };
            if m.code == "::" {
                bar(x);
                bar(x + w - sw);
            } else {
                bar(m.middle() - sw / 2.);
            }
            if m.code == ",?" {
                let inset = w * 0.10;
                let end = y + height;
                let mid = y + height / 2.;
                let left = x + inset;
                let right = x + w - inset;
                let _ = write!(
                    out,
                    r##"<path class="optional-bar" d="M{left} {y}Q{} {mid} {left} {end}M{right} {y}Q{} {mid} {right} {end}" fill="none" stroke="#ef001c" stroke-width="{sw}"/>"##,
                    x - inset,
                    x + w + inset
                );
            }
            out.push_str("</g>");
        }
    }
    out.push_str(r#"</g><g class="ancient">"#);
    for sign in &system.ancient {
        let face = if sign.tradition == Tradition::Gall {
            gall
        } else {
            laon
        };
        let Some(b) = face.glyph_bounding_box(sign.glyph) else {
            continue;
        };
        let r = sign.region;
        let scale = r.height() as f32 / f32::from(b.height());
        let base = r.bottom as f32 + scale * f32::from(b.y_min);
        let source = if sign.contextual {
            "contexto da faixa"
        } else if sign.trained {
            "amostra"
        } else {
            "fonte"
        };
        let (class, status) = match sign.group {
            Some(i) => ("exported", format!("grupo {} no GABC", i + 1)),
            None => ("candidate", "apenas visual".into()),
        };
        let vertical = sign
            .height
            .zip(sign.height_similarity)
            .map_or_else(String::new, |(h, score)| {
                format!(" · altura h{h}, aderência {:.2}", score)
            });
        let _ = write!(
            out,
            r#"<g class="{class}"><title>{} · {} · semelhança {:.2} · {source} · {status}{vertical}</title>"#,
            sign.tradition.label(),
            xml(&sign.export_code()),
            sign.similarity
        );
        glyph(
            out,
            face,
            sign.glyph,
            r.left as f32,
            r.width() as f32,
            base,
            scale,
        );
        out.push_str("</g>");
    }
    out.push_str(r#"</g><g class="lyrics">"#);
    for c in &system.characters {
        let Some(id) = text.glyph_index(c.ch) else {
            continue;
        };
        let mut base = c.baseline;
        let mut scale = gap * 1.25 / f32::from(text.units_per_em());
        if let Some(h) = c.cap_height
            && let Some(b) = text.glyph_bounding_box(id)
        {
            scale = h / f32::from(b.height());
            base += scale * f32::from(b.y_min);
        }
        let _ = write!(
            out,
            "<g><title>OCR · {} · semelhança {:.2}</title>",
            xml(&c.ch.to_string()),
            c.similarity
        );
        glyph(
            out,
            text,
            id,
            c.left as f32,
            c.right as f32 - c.left as f32,
            base,
            scale,
        );
        out.push_str("</g>");
    }
    out.push_str("</g>");
}

impl Recognition {
    /// SVG independente, com a página original sob tudo o que foi reconhecido, em vermelho.
    /// Passe a mesma imagem usada em `transcribe`, sem corrigir a inclinação.
    pub fn overlay_svg(&self, image: &Image) -> Result<String, String> {
        let (w, h) = (image.width, image.height);
        // Sem arquivo de origem, só existem os tons de cinza.
        let encoded;
        let (mime, bytes) = match &image.source {
            Some(source) => (source.mime, &source.bytes),
            None => {
                encoded = encode_png(w, h, png::ColorType::Grayscale, &image.gray)?;
                ("image/png", &encoded)
            }
        };
        let mut out = Self::svg_header(w, h);
        let _ = write!(
            out,
            r#"<rect width="{w}" height="{h}" fill="white"/><image class="original" width="{w}" height="{h}" xlink:href="data:{mime};base64,{}"/>"#,
            STANDARD.encode(bytes)
        );
        Ok(self.draw_prediction(out, image))
    }

    /// Camada transparente para sobrepor à página já exibida pelo editor.
    pub fn prediction_svg(&self, image: &Image) -> String {
        self.draw_prediction(Self::svg_header(image.width, image.height), image)
    }

    fn svg_header(w: usize, h: usize) -> String {
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="{w}" height="{h}" viewBox="0 0 {w} {h}">"#
        )
    }

    fn draw_prediction(&self, mut out: String, image: &Image) -> String {
        let (w, h) = (image.width, image.height);
        let mut prefix = String::new();
        if self.warp.is_some() {
            let mut hash = DefaultHasher::new();
            (w, h, &image.gray, &self.gabc).hash(&mut hash);
            prefix = format!("omr-{:016x}", hash.finish());
            let _ = write!(
                out,
                r##"<g class="prediction" fill="#ef001c" opacity=".84" data-geometry="vertical"><defs><g id="{prefix}-rectified">"##
            );
        } else {
            let _ = write!(
                out,
                r##"<g class="prediction" fill="#ef001c" opacity=".84" transform="matrix(1 {} 0 1 0 {})">"##,
                self.slope,
                -self.slope * w as f32 / 2.
            );
        }
        let music = &crate::templates::faces()[0];
        let text = Face::parse(include_bytes!("../../ui/fonts/lmroman10-regular.otf"), 0).unwrap();
        let (gall, laon) = (Tradition::Gall.face(), Tradition::Laon.face());
        for system in &self.systems {
            draw(&mut out, system, music, &text, [&gall, &laon]);
        }
        if let Some(warp) = &self.warp {
            out.push_str("</g>");
            // O SVG não tem transformação não linear. Reutilize a hipótese
            // vetorial em faixas recortadas no plano da foto, aproximando o
            // mapa vertical por matrizes locais. x permanece invariável.
            let step = (w / 100).clamp(2, 8);
            for left in (0..w).step_by(step) {
                let right = (left + step).min(w);
                let _ = write!(
                    out,
                    r#"<clipPath id="{prefix}-strip-{left}" clipPathUnits="userSpaceOnUse"><rect x="{left}" y="0" width="{}" height="{h}"/></clipPath>"#,
                    right - left
                );
            }
            out.push_str("</defs>");
            for left in (0..w).step_by(step) {
                let right = (left + step).min(w);
                let mid = (left + right) as f32 / 2.;
                let (scale, offset) = warp.at(mid);
                let (sl, ol) = warp.at(left as f32);
                let (sr, or) = warp.at(right as f32);
                let slope = (or - ol + (sr - sl) * warp.center) / (right - left) as f32;
                let base = offset - slope * mid;
                let _ = write!(
                    out,
                    r##"<g clip-path="url(#{prefix}-strip-{left})"><use xlink:href="#{prefix}-rectified" transform="matrix(1 {slope:.6} 0 {scale:.6} 0 {base:.6})"/></g>"##
                );
            }
        }
        out.push_str("</g></svg>");
        out
    }
}
