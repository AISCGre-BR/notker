use crate::font::{UNIT, raster};
use std::sync::OnceLock;
use ttf_parser::{Face, GlyphId};

pub const SCALE: &[u8] = b"abcdefghijklm";

pub struct Template {
    pub name: String,
    pub id: GlyphId,
    pub cols: Vec<u128>,
    pub pitches: Vec<i32>,
    pub suffix: &'static str,
    pub center: i32,
    pub ink: i32,
}

impl Template {
    pub fn gabc(&self, start: i32) -> Option<String> {
        let mut s = String::new();
        for step in &self.pitches {
            let mut c = *SCALE.get((start + step) as usize)? as char;
            if self.suffix == "diamond" {
                c = c.to_ascii_uppercase()
            }
            s.push(c);
        }
        if self.suffix == "quilisma" {
            s.insert(1, 'w');
        } else if self.suffix != "diamond" {
            s.push_str(self.suffix)
        }
        Some(s)
    }
}

pub fn center(cols: &[u128]) -> (i32, i32) {
    let (mut sum, mut count) = (0, 0);
    for &col in cols {
        let mut c = col;
        while c > 0 {
            sum += c.trailing_zeros() as i32;
            count += 1;
            c &= c - 1;
        }
    }
    ((sum + count / 2) / count.max(1), count)
}

pub fn templates() -> &'static [Template] {
    static ALL: OnceLock<Vec<Template>> = OnceLock::new();
    ALL.get_or_init(|| {
        let font = Face::parse(include_bytes!("../../ui/fonts/greciliae.ttf"), 0).unwrap();
        let glyphs: std::collections::HashMap<_, _> = (0..font.number_of_glyphs())
            .filter_map(|i| {
                let id = GlyphId(i);
                Some((font.glyph_name(id)?, id))
            })
            .collect();
        let mut list = vec![];
        let mut add = |name: &str, pitches: Vec<i32>, suffix: &'static str| {
            let Some(&id) = glyphs.get(name) else { return };
            let scale = UNIT / 315.;
            let cols = raster(&font, id, scale, 64. + 67. * scale);
            if cols.is_empty() {
                return;
            }
            let (center, ink) = center(&cols);
            list.push(Template {
                name: name.to_owned(),
                id,
                cols,
                pitches,
                suffix,
                center,
                ink,
            });
        };
        for (name, suffix) in [
            ("Punctum", ""),
            ("Virga", "v"),
            ("VirgaLongqueue", "v"),
            ("VirgaReversa", "V"),
            ("DescendensPunctumInclinatum", "diamond"),
            ("AscendensPunctumInclinatum", "diamond"),
            ("Quilisma", "w"),
            ("Flat", "x"),
            ("Natural", "y"),
            ("Sharp", "#"),
        ] {
            add(name, vec![0], suffix);
        }
        let intervals = ["One", "Two", "Three", "Four", "Five"];
        for (i, a) in intervals.iter().enumerate() {
            let up = i as i32 + 1;
            add(&format!("QuilismaPes{a}Nothing"), vec![0, up], "quilisma");
            for (kind, d) in [("Pes", up), ("Flexus", -up), ("FlexusLongqueue", -up)] {
                add(&format!("{kind}{a}Nothing"), vec![0, d], "");
                add(&format!("{kind}{a}Deminutus"), vec![0, d], "~");
            }
            for (j, b) in intervals.iter().enumerate() {
                let down = j as i32 + 1;
                for (kind, d, e) in [
                    ("Torculus", up, -down),
                    ("Porrectus", -up, down),
                    ("Scandicus", up, down),
                ] {
                    add(&format!("{kind}{a}{b}Nothing"), vec![0, d, d + e], "");
                }
            }
        }
        list
    })
}
