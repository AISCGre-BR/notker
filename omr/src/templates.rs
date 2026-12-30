use crate::font::{UNIT, raster};
use std::sync::OnceLock;
use ttf_parser::{Face, GlyphId};

pub const SCALE: &[u8] = b"abcdefghijklm";

pub struct Template {
    pub name: String,
    pub id: GlyphId,
    pub font: usize,
    pub cols: Vec<u128>,
    pub pitches: Vec<i32>,
    pub whole_only: bool,
    pub first: &'static str,
    pub second: &'static str,
    pub prefix: &'static str,
    pub suffix: &'static str,
    pub center: i32,
    pub ink: i32,
}

impl Template {
    pub fn gabc(&self, start: i32) -> Option<String> {
        let mut s = self.prefix.to_owned();
        for (i, step) in self.pitches.iter().enumerate() {
            let mut c = *SCALE.get((start + step) as usize)? as char;
            if self.first == "diamond" {
                c = c.to_ascii_uppercase()
            }
            s.push(c);
            if i == 0 && self.first != "diamond" {
                s.push_str(self.first);
            } else if i == 1 {
                s.push_str(self.second);
            }
        }
        s.push_str(self.suffix);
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

pub fn faces() -> &'static [Face<'static>; 3] {
    static FACES: OnceLock<[Face<'static>; 3]> = OnceLock::new();
    FACES.get_or_init(|| {
        [
            include_bytes!("../../ui/fonts/greciliae.ttf").as_slice(),
            include_bytes!("../../ui/fonts/gregorio.ttf").as_slice(),
            include_bytes!("../../ui/fonts/granapadano.ttf").as_slice(),
        ]
        .map(|bytes| Face::parse(bytes, 0).unwrap())
    })
}

pub fn templates() -> &'static [Template] {
    static ALL: OnceLock<Vec<Template>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut list = vec![];
        for (index, font) in faces().iter().enumerate() {
            populate(&mut list, index, font);
        }
        list
    })
}

fn populate(list: &mut Vec<Template>, index: usize, font: &Face<'_>) {
    let glyphs: std::collections::HashMap<_, _> = (0..font.number_of_glyphs())
        .filter_map(|i| {
            let id = GlyphId(i);
            Some((font.glyph_name(id)?, id))
        })
        .collect();
    let mut add = |name: &str,
                   pitches: &[i32],
                   first: &'static str,
                   suffix: &'static str,
                   whole_only: bool| {
        let Some(&id) = glyphs.get(name) else { return };
        let scale = UNIT / 315.;
        let cols = raster(font, id, scale, 64. + 67. * scale);
        if cols.is_empty() {
            return;
        }
        let (center, ink) = center(&cols);
        list.push(Template {
            name: name.to_owned(),
            id,
            cols,
            pitches: pitches.to_vec(),
            first,
            second: if name.starts_with("PesAscendensOriscus") {
                "O1"
            } else if name.starts_with("PesDescendensOriscus") || name.starts_with("Salicus") {
                "O"
            } else {
                ""
            },
            prefix: if name.contains("InitioDebilis") {
                "-"
            } else {
                ""
            },
            suffix,
            font: index,
            whole_only: whole_only || index != 0,
            center,
            ink,
        });
    };
    for (name, first) in [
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
        add(name, &[0], first, "", false);
    }
    let intervals = ["One", "Two", "Three", "Four", "Five"];
    for (i, a) in intervals.iter().enumerate() {
        let up = i as i32 + 1;
        add(&format!("QuilismaPes{a}Nothing"), &[0, up], "w", "", false);
        for (kind, d) in [("Pes", up), ("Flexus", -up), ("FlexusLongqueue", -up)] {
            add(&format!("{kind}{a}Nothing"), &[0, d], "", "", false);
            add(&format!("{kind}{a}Deminutus"), &[0, d], "", "~", false);
        }
        for (j, b) in intervals.iter().enumerate() {
            let down = j as i32 + 1;
            for (kind, d, e) in [
                ("Torculus", up, -down),
                ("Porrectus", -up, down),
                ("Scandicus", up, down),
            ] {
                add(
                    &format!("{kind}{a}{b}Nothing"),
                    &[0, d, d + e],
                    "",
                    "",
                    false,
                );
            }
        }
    }

    // As variantes raras só disputam faixas inteiras. No interior de uma
    // ligadura, um corte parcial pode imitar uma liquescência ou um oriscus.
    for (name, first, tail) in [
        ("StansPunctumInclinatum", "diamond", ""),
        ("PunctumInclinatumDeminutus", "diamond", "~"),
        ("PunctumInclinatumAuctus", "diamond", "<"),
        ("PunctumAscendens", "", "<"),
        ("PunctumDescendens", "", ">"),
        ("PunctumDeminutus", "", "~"),
        ("Stropha", "s", ""),
        ("StrophaAucta", "s", "<"),
        ("StrophaAuctaLongtail", "s", "<"),
        ("AscendensOriscus", "o1", ""),
        ("DescendensOriscus", "o", ""),
        ("VirgaOpenqueue", "v", ""),
        ("VirgaReversaLongqueue", "V", ""),
        ("VirgaReversaOpenqueue", "V", ""),
    ] {
        add(name, &[0], first, tail, true);
    }
    for queue in ["", "Longqueue", "Openqueue"] {
        for (ending, tail) in [("Ascendens", "<"), ("Descendens", ">")] {
            add(
                &format!("VirgaReversa{queue}{ending}"),
                &[0],
                "V",
                tail,
                true,
            );
        }
        add(
            &format!("AscendensOriscusScapus{queue}"),
            &[0],
            "O1",
            "",
            true,
        );
        add(
            &format!("DescendensOriscusScapus{queue}"),
            &[0],
            "O",
            "",
            true,
        );
    }
    for (ending, tail) in [
        ("Nothing", ""),
        ("Deminutus", "~"),
        ("Ascendens", "<"),
        ("Descendens", ">"),
    ] {
        let mut variant = |name: &str, steps: &[i32], shape| {
            add(&format!("{name}{ending}"), steps, shape, tail, true);
        };
        for (i, a) in intervals.iter().enumerate() {
            let u = i as i32 + 1;
            if tail == "~" {
                variant(&format!("QuilismaPes{a}"), &[0, u], "w");
            }
            if matches!(tail, "<" | ">") {
                variant(&format!("PesQuadratum{a}"), &[0, u], "");
                variant(&format!("QuilismaPesQuadratum{a}"), &[0, u], "w");
                for queue in ["", "Longqueue", "Openqueue"] {
                    variant(&format!("Flexus{queue}{a}"), &[0, -u], "");
                }
            }
            for (j, b) in intervals.iter().enumerate() {
                let v = j as i32 + 1;
                if !tail.is_empty() {
                    variant(&format!("Torculus{a}{b}"), &[0, u, u - v], "");
                    variant(&format!("Porrectus{a}{b}"), &[0, -u, v - u], "");
                }
                if tail == "~" {
                    variant(&format!("Scandicus{a}{b}"), &[0, u, u + v], "");
                }
                variant(&format!("PorrectusLongqueue{a}{b}"), &[0, -u, v - u], "");
                variant(&format!("TorculusQuilisma{a}{b}"), &[0, u, u - v], "w");
                for (k, c) in intervals.iter().enumerate() {
                    let w = k as i32 + 1;
                    let steps = [0, u, u - v, u - v + w];
                    variant(&format!("TorculusResupinus{a}{b}{c}"), &steps, "");
                    variant(&format!("TorculusResupinusQuilisma{a}{b}{c}"), &steps, "w");
                    for queue in ["", "Longqueue"] {
                        variant(
                            &format!("PorrectusFlexus{queue}{a}{b}{c}"),
                            &[0, -u, v - u, v - u - w],
                            "",
                        );
                    }
                }
            }
        }
    }

    // Formas estruturalmente distintas: os modificadores pertencem à
    // nota que os origina, e não necessariamente à primeira do neuma.
    for (i, a) in intervals.iter().enumerate() {
        let u = i as i32 + 1;
        for (ending, tail) in [
            ("Nothing", ""),
            ("Deminutus", "~"),
            ("Ascendens", "<"),
            ("Descendens", ">"),
        ] {
            for queue in ["", "Longqueue", "Openqueue"] {
                for (kind, shape) in [
                    ("PesQuassus", "o"),
                    ("PesQuassusInusitatus", "o0"),
                    ("FlexusOriscus", "o"),
                    ("FlexusOriscusInusitatus", "o1"),
                    ("FlexusOriscusScapus", "O"),
                    ("FlexusOriscusScapusInusitatus", "O1"),
                ] {
                    let d = if kind.starts_with("Pes") { u } else { -u };
                    add(
                        &format!("{kind}{queue}{a}{ending}"),
                        &[0, d],
                        shape,
                        tail,
                        true,
                    );
                }
                if tail.is_empty() {
                    add(
                        &format!("PesQuadratum{queue}{a}Nothing"),
                        &[0, u],
                        "q",
                        "",
                        true,
                    );
                    add(
                        &format!("QuilismaPesQuadratum{queue}{a}Nothing"),
                        &[0, u],
                        "W",
                        "",
                        true,
                    );
                }
            }
            if tail.is_empty() {
                for kind in ["PesAscendensOriscus", "PesDescendensOriscus"] {
                    add(&format!("{kind}{a}Nothing"), &[0, u], "", "", true);
                }
            }
            let debilis_end = if tail.is_empty() { "" } else { ending };
            for kind in ["Pes", "PesQuadratum"] {
                add(
                    &format!("{kind}{a}InitioDebilis{debilis_end}"),
                    &[0, u],
                    "",
                    tail,
                    true,
                );
            }
            for (j, b) in intervals.iter().enumerate() {
                let v = j as i32 + 1;
                add(
                    &format!("Torculus{a}{b}InitioDebilis{debilis_end}"),
                    &[0, u, u - v],
                    "",
                    tail,
                    true,
                );
                for queue in ["", "Longqueue"] {
                    add(
                        &format!("Salicus{queue}{a}{b}{ending}"),
                        &[0, u, u + v],
                        "",
                        tail,
                        true,
                    );
                    if tail == "~" {
                        add(
                            &format!("Ancus{queue}{a}{b}Deminutus"),
                            &[0, -u, -u - v],
                            "",
                            "~",
                            true,
                        );
                    }
                }
                for (k, c) in intervals.iter().enumerate() {
                    let w = k as i32 + 1;
                    add(
                        &format!("TorculusResupinus{a}{b}{c}InitioDebilis{debilis_end}"),
                        &[0, u, u - v, u - v + w],
                        "",
                        tail,
                        true,
                    );
                    add(
                        &format!("SalicusFlexus{a}{b}{c}{ending}"),
                        &[0, u, u + v, u + v - w],
                        "",
                        tail,
                        true,
                    );
                    if tail == "~" {
                        for (kind, shape) in [
                            ("TorculusLiquescens", ""),
                            ("TorculusLiquescensQuilisma", "w"),
                        ] {
                            add(
                                &format!("{kind}{a}{b}{c}Deminutus"),
                                &[0, u, u - v, u - v - w],
                                shape,
                                "~",
                                true,
                            );
                        }
                    }
                }
            }
        }
    }
}
