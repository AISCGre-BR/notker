//! Reconhecimento local de canto gregoriano impresso. A saída é um rascunho
//! para conferência no editor, validado pelo leitor GABC do Notker.
mod align;
mod clefs;
mod font;
mod image;
mod layers;
mod lighting;
pub use layers::{Region, Triplex};
mod music;
mod native;
mod overlay;
mod refine;
mod rhythm;
mod staff;
mod structure;
mod symbols;
mod templates;
mod text;
mod warp;
pub use symbols::{AncientSign, NabcHeights, NabcModel, Tradition};

pub use image::Image;
pub use music::Mark;
pub use staff::Staff;
pub use text::Character;

#[derive(Debug)]
pub struct System {
    pub staff: Staff,
    /// Inclui o início de página, mesmo quando a peça vem da página anterior.
    pub starts_piece: bool,
    pub triplex: Option<Triplex>,
    pub ancient: Vec<AncientSign>,
    pub clef: Option<String>,
    pub marks: Vec<Mark>,
    pub characters: Vec<Character>,
}

#[derive(Debug)]
pub struct Piece {
    /// Intervalo de pautas em Recognition::systems, começando em zero.
    pub systems: std::ops::Range<usize>,
    pub gabc: String,
}

#[derive(Debug)]
pub struct Recognition {
    /// Uma entrada por canto ou fragmento detectado nesta página.
    pub pieces: Vec<Piece>,
    /// Inclinação linear em px/px; zero quando a retificação é não linear.
    /// Use original_point para mapear coordenadas em todos os casos.
    pub slope: f32,
    pub(crate) warp: Option<warp::Warp>,
    pub systems: Vec<System>,
    pub gabc: String,
    pub warnings: Vec<String>,
}

impl Recognition {
    /// Converte as coordenadas do plano de leitura para a foto de origem.
    /// Passe a mesma imagem fornecida ao reconhecimento.
    pub fn original_point(&self, image: &Image, x: f32, y: f32) -> (f32, f32) {
        let y = if let Some(warp) = &self.warp {
            let (scale, offset) = warp.at(x);
            scale * y + offset
        } else {
            y + (x - image.width as f32 / 2.) * self.slope
        };
        (x, y)
    }
}

#[derive(Default, Debug, Clone, Copy)]
pub enum Lyrics<'a> {
    /// Estima as letras impressas em Latin Modern Roman.
    #[default]
    Auto,
    /// Mantém os grupos musicais sem texto.
    Skip,
    /// Letra já separada por sílabas, por exemplo "Ky-ri-e e-le-i-son".
    Supplied(&'a str),
}

pub fn recognize(image: &Image) -> Result<Recognition, String> {
    transcribe(image, Lyrics::Auto)
}

pub fn transcribe(image: &Image, lyrics: Lyrics<'_>) -> Result<Recognition, String> {
    recognize_with(
        image,
        Options {
            lyrics,
            ..Options::default()
        },
    )
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Options<'a> {
    pub lyrics: Lyrics<'a>,
    /// Inclui no GABC as hipóteses mais fortes das duas tradições.
    pub export_nabc: bool,
    pub nabc_model: Option<&'a NabcModel>,
    /// Método de estimativa da altura gráfica NABC.
    pub nabc_heights: NabcHeights,
    /// São Galo acima e Laon abaixo. A ordem dos campos GABC não muda.
    pub laon_below: bool,
}

pub fn recognize_with(image: &Image, options: Options<'_>) -> Result<Recognition, String> {
    let lyrics = options.lyrics;
    let mut systems: Vec<System> = vec![];
    let mut warnings = vec![];

    let mut current = String::new();
    let mut supplied = Vec::new();
    if let Lyrics::Supplied(value) = lyrics {
        if value.contains(['(', ')', '%', '<', '>', '[', ']', '{', '}', '|', '\\']) {
            return Err("Forneça apenas a letra silabada, sem comandos GABC.".into());
        }
        for word in value.split_whitespace() {
            for (i, part) in word.split('-').enumerate() {
                if part.is_empty() {
                    return Err("Sílaba vazia na letra fornecida.".into());
                }
                supplied.push((part, i > 0));
            }
        }
    }
    let mut count = 0;
    let normalized = lighting::normalize(image);
    let image = if let Some(page) = &normalized {
        warnings.push("Iluminação desigual compensada.".into());
        page
    } else {
        image
    };
    let mut staves = staff::detect(image);
    let mut warp = None;
    let mut warped = None;
    if staves.is_empty()
        || staves.iter().any(|s| {
            (s.right.saturating_sub(s.left) as f32) < image.width as f32 * 0.70
                || s.bands.iter().any(|(a, b)| (b - a) as f32 >= s.gap * 0.16)
        })
    {
        let mut quality = staff::quality(&staves);
        for strict in [true, false] {
            let Some(geometry) = warp::estimate(image, strict) else {
                continue;
            };
            let page = geometry.apply(image);
            let found = staff::detect(&page);
            let score = staff::quality(&found);
            // Retificação só é aceita se recuperar tetragramas nítidos,
            // sem reduzir o número de pautas. Nenhum GABC guia a escolha.
            if !found.is_empty() && found.len() >= staves.len() && score > quality {
                quality = score;
                staves = found;
                warped = Some(page);
                warp = Some(geometry);
            }
        }
        if warp.is_some() {
            warnings.push("Curvatura ou perspectiva vertical dos tetragramas compensada.".into());
        }
    }
    let image = warped.as_ref().unwrap_or(image);
    let corrected = if warp.is_some() {
        None
    } else if staves.is_empty() {
        staff::straighten(image)
    } else {
        layers::fine_slope(image, &staves).map(|slope| (staff::correct(image, slope), slope))
    };
    let (image, slope) = if let Some((page, slope)) = &corrected {
        let found = staff::detect(page);
        if !found.is_empty() && found.len() >= staves.len() {
            staves = found;
            warnings.push(format!(
                "Inclinação corrigida: {:.2}°.",
                slope.atan().to_degrees()
            ));
            (page, *slope)
        } else {
            (image, 0.)
        }
    } else {
        (image, 0.)
    };
    let bases = layers::candidates(image, &staves);
    let mut mask = bases.iter().any(Option::is_some).then(|| Image {
        width: image.width,
        height: image.height,
        gray: image
            .gray
            .iter()
            .map(|&v| if v < 128 { 0 } else { 255 })
            .collect(),
        source: None,
    });
    let binary_staves = mask.as_ref().map_or_else(Vec::new, staff::detect);
    let mut previous = 0;
    for (mut staff, base) in staves.into_iter().zip(bases) {
        let mut triplex =
            base.and_then(|row| layers::separate(image, &staff, row, previous, mask.as_mut()));
        if options.laon_below
            && let Some(t) = &mut triplex
        {
            std::mem::swap(&mut t.laon, &mut t.gall);
        }
        previous =
            base.unwrap_or((staff.top + 5.2 * staff.gap) as usize) + (0.4 * staff.gap) as usize;
        let input = if triplex.as_ref().is_some_and(|t| !t.text.is_empty()) {
            let binary = mask.as_ref().unwrap();
            if let Some(b) = binary_staves
                .iter()
                .find(|b| (b.top - staff.top).abs() < staff.gap * 0.3)
            {
                staff = b.clone();
            }
            binary
        } else {
            image
        };
        let (clef, marks) = music::read(input, &staff, image);
        let number = systems.len() + 1;
        if !marks.iter().any(Mark::is_note) {
            warnings.push(format!(
                "Pauta em y={:.0} sem notas identificadas, omitida.",
                staff.top
            ));
            continue;
        }
        if clef.is_none() {
            warnings.push(format!(
                "Pauta {number}: confira a clave, que não pôde ser identificada."
            ));
        }
        // Uma barra dupla interna também pode introduzir o versículo.
        // Na virada da pauta, exija ainda recuo, nova clave ou capitular.
        let initial = text::initial(image, &staff, triplex.as_ref().map(|t| t.baseline));
        let starts_piece = systems.last().is_none_or(|last| {
            let closed = last.marks.last().is_some_and(|m| m.code == "::");
            let indent = staff.left.saturating_sub(last.staff.left) as f32 > 1.25 * staff.gap;
            let changed = clef.is_some() && last.clef.is_some() && clef != last.clef;
            (closed && (indent || changed || initial.is_some())) || (indent && initial.is_some())
        });
        let characters = if matches!(lyrics, Lyrics::Auto) {
            let mut chars = if let Some(t) = triplex.as_mut().filter(|t| !t.text.is_empty()) {
                symbols::read_text(image, &staff, t)
            } else {
                text::read(image, &staff)
            };
            if starts_piece && let Some(initial) = initial {
                chars.insert(0, initial);
            }
            if chars.is_empty() {
                warnings.push(format!("Pauta {number}: letra não identificada."));
            } else if chars.iter().any(|c| c.similarity < 0.75) {
                warnings.push(format!("Pauta {number}: há letras de leitura incerta."));
            }
            chars
        } else {
            vec![]
        };
        let uncertain = marks.iter().filter(|m| m.similarity < 0.75).count();
        if uncertain > 0 {
            warnings.push(format!(
                "Pauta {number}: confira {uncertain} figura(s) de baixa semelhança."
            ));
        }
        let system = System {
            starts_piece,
            ancient: triplex.as_ref().map_or_else(Vec::new, |t| {
                symbols::ancient(image, t, staff.gap, options.nabc_model)
            }),
            triplex,
            staff,
            clef,
            marks,
            characters,
        };
        systems.push(system);
    }
    symbols::follow_page(image, &mut systems);
    let mut exported = 0;
    let mut heights = 0;
    let mut continuation = false;
    let mut pieces: Vec<Piece> = vec![];
    for (index, system) in systems.iter_mut().enumerate() {
        if system.starts_piece {
            current.clear();
            continuation = false;
            pieces.push(Piece {
                systems: index..index,
                gabc: String::new(),
            });
        }
        let piece = pieces.last_mut().unwrap();
        piece.systems.end = index + 1;
        let gabc = &mut piece.gabc;
        let key =
            system
                .clef
                .as_deref()
                .unwrap_or(if current.is_empty() { "c4" } else { &current });
        if key != current {
            continuation = false;
            gabc.push_str(&format!("({key})"));
            current = key.to_string();
        }
        let mut groups = align::groups(system);
        if options.export_nabc {
            let (signs, vertical) = align::assign(system, &mut groups, options.nabc_heights);
            exported += signs;
            heights += vertical;
        }
        for mut group in groups {
            if group.bar
                && matches!(
                    group.code.as_bytes(),
                    [b'c' | b'f', b'1'..=b'4'] | [b'c' | b'f', b'b', b'1'..=b'4']
                )
            {
                // A clave nova continua em vigor até a próxima mudança.
                current.clone_from(&group.code);
            }
            if continuation && !group.bar && !group.lyric.is_empty() {
                group.joined = true;
            }
            continuation = false;
            if !group.bar {
                if let Some(&(part, joined)) = supplied.get(count) {
                    group.lyric = part.into();
                    group.joined = joined;
                }
                count += 1;
            }
            if group.joined && gabc.ends_with('\n') {
                // Mudança de pauta no meio da mesma palavra.
                gabc.pop();
            } else if !group.joined && !gabc.ends_with('\n') {
                gabc.push(' ');
            }
            gabc.push_str(&group.lyric);
            gabc.push('(');
            gabc.push_str(&group.code);
            if group.nabc.iter().any(|field| !field.is_empty()) {
                for field in &group.nabc {
                    gabc.push('|');
                    gabc.push_str(field);
                }
            }
            gabc.push(')');
        }
        continuation = system.characters.last().is_some_and(|c| c.ch == '-')
            && system
                .marks
                .last()
                .is_some_and(|m| !m.is_bar() && !m.is_clef());
        gabc.push('\n');
    }
    if systems.is_empty() {
        return Err("Nenhuma pauta de quatro linhas com notas reconhecíveis.".into());
    }
    if matches!(lyrics, Lyrics::Supplied(_)) && count != supplied.len() {
        return Err(format!(
            "Foram identificados {count} grupos musicais, mas a letra contém {} sílabas.",
            supplied.len()
        ));
    }
    let mut gabc = String::from("%%\n");
    for piece in &mut pieces {
        gabc.push_str(&piece.gabc);
        let header = if piece.gabc.contains('|') {
            "nabc-lines: 2;\n%%\n"
        } else {
            "%%\n"
        };
        piece.gabc.insert_str(0, header);
        notker::document::Format::Gabc.parse(&piece.gabc)?;
    }
    if exported > 0 {
        gabc.insert_str(0, "nabc-lines: 2;\n");
        if heights > 0 {
            warnings.push(format!(
                "NABC: {heights} alturas não padrão estimadas; confira a posição gráfica."
            ));
        }
        warnings.push(format!("NABC experimental: {exported} sinais incluídos. Confira as duas tradições e o alinhamento."));
    } else if options.export_nabc {
        warnings.push(
            "Nenhum sinal NABC com semelhança e alinhamento suficientes para exportar.".into(),
        );
    }
    notker::document::Format::Gabc.parse(&gabc)?;
    Ok(Recognition {
        pieces,
        slope,
        warp,
        systems,
        gabc,
        warnings,
    })
}
