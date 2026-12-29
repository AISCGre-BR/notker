//! Reconhecimento local de canto gregoriano impresso. A saída é um rascunho
//! para conferência no editor, validado pelo leitor GABC do Notker.
mod align;
mod font;
mod image;
mod layers;
pub use layers::{Triplex,Region};
mod music;
mod overlay;
mod refine;
mod staff;
mod templates;
mod text;
mod symbols;
pub use symbols::{AncientSign,Tradition};

pub use image::Image;
pub use music::Mark;
pub use staff::Staff;
pub use text::Character;

#[derive(Debug)]
pub struct System {
    pub staff: Staff,
    pub triplex: Option<Triplex>,
    pub ancient:Vec<AncientSign>,
    pub clef: Option<String>,
    pub marks: Vec<Mark>,
    pub characters: Vec<Character>,
}

#[derive(Debug)]
pub struct Recognition {
    /// Para voltar à imagem original, some (x − largura/2) × slope a y.
    pub slope: f32,
    pub systems: Vec<System>,
    pub gabc: String,
    pub warnings: Vec<String>,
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
    let mut systems = vec![];
    let mut warnings = vec![];
    let mut gabc = "%%\n".to_string();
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
    let mut staves = staff::detect(image);
    let corrected = if staves.is_empty() {
        staff::straighten(image)
    } else {
        layers::fine_slope(image,&staves).map(|slope|(staff::correct(image,slope),slope))
    };
    let (image, slope) = if let Some((page, slope)) = &corrected {
        staves = staff::detect(page);
        warnings.push(format!(
            "Inclinação corrigida: {:.2}°.",
            slope.atan().to_degrees()
        ));
        (page, *slope)
    } else {
        (image, 0.)
    };
    let bases=layers::candidates(image,&staves);
    let mut mask=bases.iter().any(Option::is_some).then(||Image{
        width:image.width,height:image.height,gray:image.gray.iter().map(|&v|if v<128{0}else{255}).collect(),source:None
    });
    let mut previous=0;
    for (mut staff,base) in staves.into_iter().zip(bases) {
        let mut triplex=base.and_then(|row|layers::separate(image,&staff,row,previous,mask.as_mut()?));
        previous=base.unwrap_or((staff.top+5.2*staff.gap) as usize)+(0.4*staff.gap) as usize;
        let input=if triplex.is_some(){
            let binary=mask.as_ref().unwrap();
            if let Some(b)=staff::detect(binary).into_iter().find(|b|(b.top-staff.top).abs()<staff.gap*0.3){staff=b;}
            binary
        }else{image};
        let (clef, marks) = music::read(input, &staff);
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
        let characters = if matches!(lyrics, Lyrics::Auto) {
            let mut chars=if let Some(t) = &mut triplex {
                let (chars, em) = symbols::text(image, t, staff.gap);
                t.em = em;
                chars
            } else {
                text::read(image, &staff)
            };
            if systems.is_empty()
                && let Some(initial) = text::initial(image, &staff, triplex.as_ref().map(|t|t.baseline))
            {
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
            ancient:triplex.as_ref().map_or_else(Vec::new,|t|symbols::ancient(image,t,staff.gap)),
            triplex,
            staff,
            clef,
            marks,
            characters,
        };
        systems.push(system);
    }
    symbols::follow_page(image, &mut systems);
    for system in &systems {
        let key = system
            .clef
            .as_deref()
            .unwrap_or(if current.is_empty() { "c4" } else { &current });
        if key != current {
            gabc.push_str(&format!("({key})"));
            current = key.to_string();
        }
        for mut group in align::groups(system) {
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
            gabc.push(')');
        }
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
    notker::document::Format::Gabc.parse(&gabc)?;
    Ok(Recognition {
        slope,
        systems,
        gabc,
        warnings,
    })
}
