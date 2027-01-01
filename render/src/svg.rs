//! Escrita do elemento SVG a partir das posições calculadas pelo layout.
use crate::greciliae::{
    BASELINE, CUSTOS_DOWN, CUSTOS_UP, FONT_SIZE, HOLLOW_LINE, LINE_GAP, NOTE_WIDTH, REPEAT_STEP,
    accidental, clef_sign, clef_width, single_sign,
};
use crate::layout::{Clef, Column, Figure, Glyph, Layout, PAPER_WIDTH, Role, System, repetitions};
use crate::signs::{Bracket, choral_sign, fixed_ledgers, nabc_choral};
use crate::text::{Format, Run, split_symbols};
use crate::{Engraving, NoteView, Page, Symbol};
use std::fmt::{self, Display, Formatter, Write};

const BAR_WIDTH: f64 = LINE_GAP / 16.0;
const MIDDLE: &str = r#" text-anchor="middle""#;
pub const EMPTY: &str = "Esta peça não contém uma melodia.";

/// Milésimos de unidade são invisíveis na página e encurtam o arquivo.
pub struct N(pub f64);

impl Display for N {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        // Somar zero evita escrever "-0".
        write!(f, "{}", (self.0 * 1000.0).round() / 1000.0 + 0.0)
    }
}

pub struct Escaped<'a>(pub &'a str);

impl Display for Escaped<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        for c in self.0.chars() {
            match c {
                '&' => f.write_str("&amp;")?,
                '<' => f.write_str("&lt;")?,
                '>' => f.write_str("&gt;")?,
                '"' => f.write_str("&quot;")?,
                // O XML 1.0 não aceita outros caracteres de controle.
                c if c < ' ' && !matches!(c, '\t' | '\n' | '\r') => (),
                '\u{fffe}' | '\u{ffff}' => (),
                c => f.write_char(c)?,
            }
        }
        Ok(())
    }
}

/// Família tipográfica com as substitutas usadas pelo editor.
pub struct Family(pub &'static str);

impl Display for Family {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "'{}', 'Liberation Serif', Junicode, serif", self.0)
    }
}

struct Drawing<'a> {
    out: String,
    page: &'a Page,
    style: &'a Engraving,
    sheet: &'a Layout<'a>,
}

/// O contorno do próprio caractere serve a qualquer forma e fonte. O branco
/// esconde as linhas da pauta.
fn hollow(g: &Glyph) -> String {
    if !g.hollow {
        return String::new();
    }
    format!(
        r##" fill="#ffffff" stroke="currentColor" stroke-width="{}" stroke-linejoin="round""##,
        N(HOLLOW_LINE)
    )
}

// Escrever em uma String não falha.
macro_rules! put {
    ($self:ident, $($arg:tt)*) => { let _ = write!($self.out, $($arg)*); };
}

/// Trechos da letra com a própria formatação.
pub fn lyric_spans(out: &mut String, runs: &[Run], size: f64, style: &Engraving) {
    for (run, (text, symbol)) in runs
        .iter()
        .flat_map(|run| split_symbols(&run.text).map(move |part| (run, part)))
    {
        let Format {
            bold,
            italic,
            elision,
            color,
            underline,
            small,
        } = run.format;
        *out += "<tspan";
        if bold {
            *out += r#" font-weight="bold""#;
        }
        if italic || elision {
            *out += r#" font-style="italic""#;
        }
        if underline {
            *out += r#" text-decoration="underline""#;
        }
        if small || elision {
            let scale = run.scale();
            let _ = write!(out, r#" font-size="{}""#, N(size * scale));
        }
        if symbol {
            let _ = write!(out, r#" fill="{}""#, style.symbol_color);
        } else if color {
            // A marca de cor precisa se destacar mesmo sem cor de rubrica.
            let color = if style.rubric_color == style.text_color {
                "#b22222"
            } else {
                &style.rubric_color
            };
            let _ = write!(out, r#" fill="{color}""#);
        }
        let _ = write!(out, ">{}</tspan>", Escaped(text));
    }
}

/// Traça o arco com largura de 0,7 em e avanço de 0,2 em, como no Gregorio
/// 6.2: as extremidades entram no espaço das letras vizinhas.
pub fn tied_lyric(
    out: &mut String,
    runs: &[Run],
    mut x: f64,
    y: f64,
    size: f64,
    color: &str,
    style: &Engraving,
) {
    for run in runs {
        if let Some(tie) = run.tie {
            let tie = if tie == "auto" { style.lyric_tie } else { tie };
            let em = size * run.scale();
            let ink = if run.format.color {
                if style.rubric_color == style.text_color {
                    "#b22222"
                } else {
                    &style.rubric_color
                }
            } else {
                color
            };
            if tie == "tilde" {
                let base = y - 0.32 * em;
                let _ = write!(
                    out,
                    r#"<path d="M{} {} C{} {} {} {} {} {}" fill="none" stroke="{}" stroke-width="{}"/>"#,
                    N(x + 0.05 * em),
                    N(base),
                    N(x + 0.2 * em),
                    N(base - 0.24 * em),
                    N(x + 0.5 * em),
                    N(base + 0.24 * em),
                    N(x + 0.65 * em),
                    N(base),
                    ink,
                    N(0.03 * em)
                );
                x += run.width(size, style.text_font);
                continue;
            }
            for (enabled, level, depth) in [
                (tie != "overtie", 0.12, 0.24),
                (tie != "undertie", -0.68, -0.24),
            ] {
                if !enabled {
                    continue;
                }
                let left = x - 0.25 * em;
                let right = x + 0.45 * em;
                let base = y + level * em;
                let control = base + depth * em;
                let _ = write!(
                    out,
                    r#"<path d="M{} {} C{} {} {} {} {} {}" fill="none" stroke="{}" stroke-width="{}"/>"#,
                    N(left),
                    N(base),
                    N(left + 0.15 * em),
                    N(control),
                    N(right - 0.15 * em),
                    N(control),
                    N(right),
                    N(base),
                    ink,
                    N(0.03 * em)
                );
            }
        } else if !run.text.is_empty() {
            let _ = write!(
                out,
                r#"<text x="{}" y="{}" font-size="{}" fill="{}">"#,
                N(x),
                N(y),
                N(size),
                color
            );
            lyric_spans(out, std::slice::from_ref(run), size, style);
            out.push_str("</text>");
        }
        x += run.width(size, style.text_font);
    }
}

pub fn draw(page: &Page, style: &Engraving, sheet: &Layout, head: &str) -> String {
    let height = sheet.width * sheet.height / PAPER_WIDTH;
    draw_area(page, style, sheet, head, [0.0, 0.0, sheet.width, height])
}

/// Desenha somente a área `[x, y, largura, altura]` da folha.
pub fn draw_area(
    page: &Page,
    style: &Engraving,
    sheet: &Layout,
    head: &str,
    area: [f64; 4],
) -> String {
    let mut drawing = Drawing {
        out: String::new(),
        page,
        style,
        sheet,
    };
    drawing.sheet(head, area);
    drawing.out
}

impl Drawing<'_> {
    fn sheet(&mut self, head: &str, [x, y, width, height]: [f64; 4]) {
        let (sheet, style) = (self.sheet, self.style);
        put!(
            self,
            r#"<svg xmlns="http://www.w3.org/2000/svg" role="img" aria-label="{}" width="{PAPER_WIDTH}" height="{}" viewBox="{} {} {} {}" font-family="{}" color="{}" fill="currentColor">{head}"#,
            Escaped(&self.page.title),
            N(PAPER_WIDTH * height / width),
            N(x),
            N(y),
            N(width),
            N(height),
            Family(style.text_font),
            style.music_color,
        );
        for line in &sheet.headings {
            let at = (sheet.width / 2.0, sheet.margin + line.y);
            if line.role != Role::Commentary {
                let (font, color) = match line.role {
                    Role::Title => (style.title_font, &style.title_color),
                    _ => (style.subtitle_font, &style.subtitle_color),
                };
                self.heading(&line.text, font, color, at, line.size);
                continue;
            }
            put!(
                self,
                r#"<text x="{}" y="{}" text-anchor="end" font-style="italic" font-family="{}" font-size="{}" fill="{}">{}</text>"#,
                N(sheet.width - sheet.margin),
                N(at.1),
                Family(style.commentary_font),
                N(line.size),
                style.commentary_color,
                Escaped(&line.text),
            );
        }
        if sheet.systems.is_empty() {
            put!(
                self,
                r#"<text x="{}" y="{}"{MIDDLE} font-size="{}">{EMPTY}</text>"#,
                N(sheet.width / 2.0),
                N(sheet.margin + 5.0 * LINE_GAP),
                N(sheet.text_size),
            );
        } else {
            self.heading(
                &sheet.mode,
                style.mode_font,
                &style.mode_color,
                (sheet.initial_x, sheet.mode_y),
                sheet.mode_size,
            );
            self.heading(
                &sheet.initial,
                style.initial_font,
                &style.initial_color,
                (sheet.initial_x, sheet.initial_y),
                sheet.initial_size,
            );
        }
        for row in &sheet.systems {
            self.system(row);
        }
        self.out += "</svg>";
    }

    fn heading(&mut self, text: &str, font: &'static str, color: &str, at: (f64, f64), size: f64) {
        if text.is_empty() {
            return;
        }
        put!(
            self,
            r#"<text x="{}" y="{}"{MIDDLE} font-size="{}" font-family="{}" fill="{color}">{}</text>"#,
            N(at.0),
            N(at.1),
            N(size),
            Family(font),
            Escaped(text),
        );
    }

    /// Texto na fonte musical. Os atributos começam com espaço.
    fn sign(&mut self, sign: impl Display, x: f64, y: f64, attributes: &str) {
        put!(
            self,
            r#"<text font-family="{}" font-size="{}""#,
            self.style.music_font,
            N(FONT_SIZE)
        );
        if x != 0.0 {
            put!(self, r#" x="{}""#, N(x));
        }
        put!(self, r#" y="{}"{attributes}>{sign}</text>"#, N(y));
    }

    fn line(&mut self, x: (f64, f64), y: (f64, f64), color: &str, width: f64) {
        put!(
            self,
            r#"<line x1="{}" x2="{}" y1="{}" y2="{}" stroke="{color}" stroke-width="{}"/>"#,
            N(x.0),
            N(x.1),
            N(y.0),
            N(y.1),
            N(width),
        );
    }

    fn staff_line(&mut self, x1: f64, x2: f64, y: f64) {
        let weight = LINE_GAP / 13.0 * self.style.staff_weight / 100.0;
        self.line((x1, x2), (y, y), &self.style.staff_color, weight);
    }

    /// Linhas suplementares até a altura `y`. Os deslocamentos partem de `y`,
    /// desenhado na coordenada `origin`.
    fn ledgers(&mut self, y: f64, origin: f64, x1: f64, x2: f64) {
        if !self.style.staff {
            return;
        }
        let bottom = self.sheet.bottom;
        let (edge, step, distance) = if y < 0.0 {
            (0.0, -LINE_GAP, -y)
        } else {
            (bottom, LINE_GAP, y - bottom)
        };
        for i in 1..=(distance / LINE_GAP).floor().max(0.0) as usize {
            self.staff_line(x1, x2, edge + i as f64 * step - y + origin);
        }
    }

    fn custos(&mut self, y: f64, at: (f64, f64), anchor: &str) {
        let sign = if y < self.sheet.bottom / 2.0 {
            CUSTOS_DOWN
        } else {
            CUSTOS_UP
        };
        self.sign(sign, at.0, at.1 + BASELINE, anchor);
    }

    fn clef(&mut self, clef: Clef, x: f64) {
        let y = f64::from(i16::from(self.page.lines) - i16::from(clef.line)) * LINE_GAP;
        self.sign(
            clef_sign(clef.key),
            x,
            y + BASELINE + LINE_GAP / 2.0,
            MIDDLE,
        );
        if clef.flat {
            let lift = clef.flat_offset();
            let x = x + clef_width(clef.key) / 2.0 + LINE_GAP / 2.0;
            self.sign('\u{e03b}', x, y + BASELINE + lift, MIDDLE);
        }
    }

    fn system(&mut self, row: &System) {
        let style = self.style;
        put!(self, r#"<g transform="translate(0 {})">"#, N(row.y));
        if style.staff {
            for i in 0..self.page.lines {
                self.staff_line(row.left, row.right, f64::from(i) * LINE_GAP);
            }
        }
        if style.notes {
            for arc in &row.arcs {
                self.arc(arc);
            }
        }
        if style.clef {
            self.clef(row.clef, row.left + clef_width(row.clef.key) / 2.0);
        }
        if let Some(y) = row.custos.filter(|_| style.notes) {
            self.ledgers(y, y, row.right - LINE_GAP, row.right);
            self.custos(y, (row.right, y), r#" text-anchor="end""#);
        }
        for col in &row.columns {
            self.column(row, col);
        }
        self.out += "</g>";
    }

    fn arc(&mut self, arc: &Bracket) {
        let Bracket { kind, x, end, y } = arc;
        let center = (x + end) / 2.0;
        let h = LINE_GAP * 0.4;
        let k = h.min((end - x) / 5.0);
        put!(self, r#"<path d="M{} {}C"#, N(*x), N(*y));
        #[rustfmt::skip]
        let points = if kind == "ob" {
            let top = y - h * 1.4;
            vec![center - k, top, center + k, top, *end, *y]
        } else {
            let top = y - h;
            vec![
                x + k, top, center - k, *y, center, top,
                center + k, *y, end - k, top, *end, *y,
            ]
        };
        for (i, n) in points.iter().enumerate() {
            put!(self, "{}{}", if i > 0 { " " } else { "" }, N(*n));
        }
        put!(
            self,
            r#"" fill="none" stroke="currentColor" stroke-width="{BAR_WIDTH}"/>"#
        );
        if kind == "ocba" {
            self.sign('\u{e000}', center, y - LINE_GAP * 0.65, MIDDLE);
        }
    }

    fn column(&mut self, row: &System, col: &Column) {
        let (style, size) = (self.style, self.sheet.text_size);
        put!(
            self,
            r#"<g data-group="{}" transform="translate({} 0)"#,
            col.index,
            N(col.x)
        );
        if row.stretch < 1.0 {
            put!(self, " scale({:.6} 1)", row.stretch);
        }
        self.out += r#"">"#;
        for item in &col.runs {
            put!(
                self,
                r#"<g transform="translate({} {})" fill="{}" font-size="{}" font-family="{}"><title>{} · {}"#,
                N(item.x),
                N(item.y),
                item.font.color(style),
                N(item.size),
                item.font.family(),
                item.font.label(),
                Escaped(item.source),
            );
            if !item.run.unsupported.is_empty() {
                let codes = item.run.unsupported.join(", ");
                put!(self, " · Sem glifo para {}", Escaped(&codes));
            }
            self.out += "</title>";
            self.nabc_signs(&item.run.signs);
            self.out += "</g>";
        }
        for g in &col.glyphs {
            if style.notes || matches!(g.symbol, Symbol::Clef { .. }) {
                self.glyph(g);
            }
        }
        for a in &col.above {
            put!(
                self,
                r#"<text x="{}" y="{}" font-family="{}" font-size="{}" font-style="{}" fill="{}">{}</text>"#,
                N(a.x),
                N(col.above_y),
                Family(if a.chord { notker::chords::FONT } else { style.above_font }),
                N(a.size),
                if a.chord { "normal" } else { "italic" },
                a.color.as_deref().unwrap_or(&style.above_color),
                Escaped(&a.text),
            );
        }
        if !col.translation.is_empty() {
            put!(
                self,
                r#"<text{MIDDLE} x="{}" y="{}" font-size="{}" font-style="italic" fill="{}">{}</text>"#,
                N(col.translation_x),
                N(col.translation_y),
                N(col.translation_size),
                col.translation_color
                    .as_deref()
                    .unwrap_or(&style.text_color),
                Escaped(&col.translation),
            );
        }
        if let Some(runs) = col
            .formatted
            .as_ref()
            .filter(|r| r.iter().any(|run| run.tie.is_some()))
        {
            put!(self, r#"<g transform="translate(0 {})">"#, N(row.lyric_y));
            tied_lyric(
                &mut self.out,
                runs,
                -col.text_left,
                0.0,
                col.size,
                col.color.as_deref().unwrap_or(&style.text_color),
                style,
            );
            self.out += "</g>";
        } else if !col.lyric.is_empty() {
            put!(
                self,
                r#"<text x="{}" y="{}" font-size="{}" fill="{}">"#,
                N(-col.text_left),
                N(row.lyric_y),
                N(col.size),
                col.color.as_deref().unwrap_or(&style.text_color),
            );
            self.lyric(col);
            self.out += "</text>";
        }
        if let Some(x) = col.hyphen {
            put!(
                self,
                r#"<text x="{}" y="{}"{MIDDLE} font-size="{}" fill="{}">-</text>"#,
                N(x),
                N(row.lyric_y),
                N(size),
                style.text_color,
            );
        }
        self.out += "</g>";
    }

    fn nabc_signs(&mut self, signs: &[crate::nabc::Sign]) {
        for sign in signs {
            put!(self, r#"<text x="{}" y="{}""#, N(sign.x), N(sign.y));
            if sign.missing {
                put!(self, r#" font-family="{}""#, Family(self.style.text_font));
            }
            put!(self, ">{}</text>", sign.char);
        }
    }

    fn lyric(&mut self, col: &Column) {
        let style = self.style;
        let Some(runs) = &col.formatted else {
            let (rubric, rest) = col.lyric.split_at(col.rubric);
            if !rubric.is_empty() {
                put!(
                    self,
                    r#"<tspan fill="{}">{rubric}</tspan>"#,
                    style.rubric_color
                );
            }
            for (part, symbol) in split_symbols(rest) {
                if symbol {
                    put!(
                        self,
                        r#"<tspan fill="{}">{part}</tspan>"#,
                        style.symbol_color
                    );
                } else {
                    put!(self, "{}", Escaped(part));
                }
            }
            return;
        };
        lyric_spans(&mut self.out, runs, col.size, style);
    }

    fn glyph(&mut self, g: &Glyph) {
        put!(self, r#"<g transform="translate({} {})">"#, N(g.x), N(g.y));
        if let Some(y) = g.custos.filter(|_| self.style.notes) {
            let x = match g.symbol {
                Symbol::Clef { key, .. } => -(clef_width(*key) + LINE_GAP) / 2.0,
                _ => 0.0,
            };
            self.ledgers(y, y, x - LINE_GAP / 2.0, x + LINE_GAP / 2.0);
            self.custos(y, (x, y), MIDDLE);
        }
        match g.symbol {
            Symbol::Note(note) => self.note(g, note),
            Symbol::Division { sign } if sign == "`" => {
                self.sign('\u{e065}', 0.0, BASELINE + 1.5 * LINE_GAP, MIDDLE);
            }
            Symbol::Division { sign } => self.division(sign),
            Symbol::Clef { key, line, flat } => {
                let (key, line, flat) = (*key, *line, *flat);
                self.clef(Clef { key, line, flat }, 0.0);
            }
            Symbol::Accidental { sign, .. } => {
                if let Some(sign) = accidental(sign) {
                    self.sign(sign, 0.0, BASELINE, MIDDLE);
                }
            }
            _ => (),
        }
        self.out += "</g>";
    }

    fn division(&mut self, sign: &str) {
        let h = self.sheet.bottom;
        self.out += r#"<path d=""#;
        // Meias barras dominicanas, contadas a partir da linha inferior.
        let half = sign
            .strip_prefix(';')
            .and_then(|n| n.parse::<usize>().ok())
            .and_then(|n| [0.75, 0.25, 1.75, 1.25, 2.75, 2.25, 3.75, 3.25].get(n.checked_sub(1)?));
        if sign == ",?" {
            let x = NOTE_WIDTH / 2.0;
            let top = -LINE_GAP / 2.0;
            let bottom = LINE_GAP / 2.0;
            put!(
                self,
                "M0 {}V{}M{} {}Q{} 0 {} {}M{} {}Q{} 0 {} {}",
                N(top),
                N(bottom),
                N(-x * 0.65),
                N(top),
                N(-x * 1.35),
                N(-x * 0.65),
                N(bottom),
                N(x * 0.65),
                N(top),
                N(x * 1.35),
                N(x * 0.65),
                N(bottom)
            );
        } else if matches!(sign, "," | "^") {
            put!(self, "M0 {}v{}", N(-LINE_GAP / 2.0), N(LINE_GAP));
        } else if let Some(center) = half {
            let y = h - center * LINE_GAP - 0.75 * LINE_GAP;
            put!(self, "M0 {}v{}", N(y), N(1.5 * LINE_GAP));
        } else if sign.starts_with(';') {
            let y = (h - 2.0 * LINE_GAP) / 2.0;
            put!(self, "M0 {}v{}", N(y), N(2.0 * LINE_GAP));
        } else if sign == "::" {
            let x = NOTE_WIDTH / 2.0;
            put!(self, "M{} 0V{}M{} 0V{}", N(-x), N(h), N(x), N(h));
        } else {
            put!(self, "M0 0V{}", N(h));
        }
        put!(
            self,
            r#"" stroke="currentColor" stroke-width="{BAR_WIDTH}"/>"#
        );
    }

    fn note(&mut self, g: &Glyph, note: &NoteView) {
        let style = self.style;
        let pitch = match note.pitch {
            Some("Do") => "Dó",
            Some("Re") => "Ré",
            Some("Fa") => "Fá",
            Some("La") => "Lá",
            Some(pitch) => pitch,
            None => "",
        };
        put!(self, r#"<g data-note="{}"><title>"#, note.index);
        if !pitch.is_empty() {
            put!(self, "{pitch} · ");
        }
        put!(self, "{}</title>", note.shape);
        self.ledgers(g.y, 0.0, -LINE_GAP / 2.0, LINE_GAP / 2.0);
        if style.staff {
            for ledger in fixed_ledgers(note, self.sheet.mm, self.sheet.bottom, g.y) {
                self.staff_line(ledger.x1, ledger.x2, ledger.y);
            }
        }
        self.choral_signs(g, note);
        if let Some(join) = g.join {
            put!(
                self,
                r#"<path d="M{} 0v{}" stroke="currentColor" stroke-width="{BAR_WIDTH}"/>"#,
                N(-NOTE_WIDTH / 2.0),
                N(join),
            );
        }
        match g.figure {
            Figure::Single => self.single(g, note),
            Figure::Compound {
                lead,
                sign,
                offset,
                rise,
            } => {
                let text: String = lead.into_iter().chain([sign]).collect();
                self.sign(text, -offset, BASELINE + rise, &hollow(g));
            }
            Figure::Continued => (),
        }
        let special = match note.special {
            Some(1) => Some('\u{e000}'),
            Some(2) => Some('\u{e001}'),
            Some(3) => Some('\u{e00c}'),
            Some(4) => Some('\u{e057}'),
            Some(5) => Some('\u{e058}'),
            _ => None,
        };
        if let Some(sign) = special {
            self.sign(sign, 0.0, (-g.y - LINE_GAP).min(-LINE_GAP), MIDDLE);
        }
        for dot in &g.dots {
            let (x, radius) = (N(NOTE_WIDTH), N(LINE_GAP / 9.0));
            put!(self, r#"<circle cx="{x}" cy="{}" r="{radius}"/>"#, N(*dot));
        }
        for s in &g.strokes {
            self.line(
                (s.start, s.end),
                (s.y, s.y),
                "currentColor",
                LINE_GAP / 12.0,
            );
        }
        if let Some(y) = g.vertical {
            let end = y + y.signum() * LINE_GAP / 3.0;
            self.line((0.0, 0.0), (y, end), "currentColor", LINE_GAP / 10.0);
        }
        self.out += "</g>";
    }

    fn single(&mut self, g: &Glyph, note: &NoteView) {
        let shape = if note.linea {
            "LineaPunctum"
        } else {
            &note.shape
        };
        let orientation = note.orientation.or(g.orientation);
        let sign = single_sign(shape, orientation, note.liquescence, note.position);
        let weak = note
            .glyph
            .as_ref()
            .is_some_and(|start| start.onset == "InitioDebilis");
        let scale = if weak {
            r#" transform="scale(.7)""#
        } else {
            ""
        };
        let attributes = format!("{MIDDLE}{scale}{}", hollow(g));
        for i in 0..repetitions(shape) {
            self.sign(sign, i as f64 * REPEAT_STEP, BASELINE, &attributes);
        }
    }

    fn choral_signs(&mut self, g: &Glyph, note: &NoteView) {
        let y = (-LINE_GAP * 0.85).min(-g.y - LINE_GAP * 0.2);
        let choral = choral_sign(note);
        if !choral.is_empty() {
            put!(
                self,
                r#"<text y="{}" font-size="{}"{MIDDLE} fill="{}">{}</text>"#,
                N(y),
                N(self.sheet.text_size * 0.65),
                self.style.rubric_color,
                Escaped(choral),
            );
        }
        if let Some(run) = nabc_choral(note) {
            let lift = if choral.is_empty() {
                0.0
            } else {
                LINE_GAP * 0.75
            };
            put!(
                self,
                r#"<g transform="translate(0 {})" font-size="{}" font-family="gregall">"#,
                N(y - lift - run.bottom),
                N(LINE_GAP * 0.65),
            );
            self.nabc_signs(&run.signs);
            self.out += "</g>";
        }
    }
}
