//! A posição NABC pertence à faixa gráfica, não à grade diatônica.
//! Mede a origem de cada glifo, descontando seu próprio ascendente/descendente.
use super::{AncientSign, Tradition};
use crate::Staff;

const PITCHES: &[u8] = b"abcdefghijklmnp";
const DEFAULT: i32 = 5;

/// Referência vertical para as hipóteses NABC.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum NabcHeights {
    /// Estima a linha de origem e o passo pela distribuição dos próprios glifos.
    /// A translação absoluta da faixa continua ambígua.
    #[default]
    Auto,
    /// Exporta as formas sem acrescentar alturas.
    Off,
    /// Calibração experimental da faixa superior de Laon do Graduale Novum.
    /// Não modifica as alturas de São Galo.
    Novum,
}

/// Insere a altura antes de prefixos, sufixos e letras. Nos glifos compostos,
/// cada altura relativa à primeira base tem de ser transladada igualmente.
pub(super) fn shifted(code: &str, level: char) -> Option<String> {
    let target = PITCHES.iter().position(|&p| char::from(p) == level)? as i32;
    if target == DEFAULT {
        return Some(code.into());
    }
    let b = code.as_bytes();
    let mut at = 0;
    let mut out = String::new();
    loop {
        let start = at;
        if !b.get(at..at + 2)?.iter().all(u8::is_ascii_lowercase)
            || ["pp", "su", "ls", "lt"].contains(&&code[at..at + 2])
        {
            return None;
        }
        at += 2;
        while b.get(at).is_some_and(|c| b"MSG><~-".contains(c)) {
            at += 1;
        }
        if matches!(b.get(at), Some(b'1'..=b'9')) {
            at += 1;
        }
        out.push_str(&code[start..at]);
        let mut relative = DEFAULT;
        if b.get(at) == Some(&b'h') {
            relative = PITCHES.iter().position(|p| Some(p) == b.get(at + 1))? as i32;
            at += 2;
        }
        let pitch = *PITCHES.get(usize::try_from(target + relative - DEFAULT).ok()?)?;
        // A omissão equivale precisamente a hf, mesmo dentro de um composto.
        if pitch != b'f' {
            out.push('h');
            out.push(char::from(pitch));
        }
        if b.get(at) != Some(&b'!') {
            out.push_str(&code[at..]);
            return Some(out);
        }
        out.push('!');
        at += 1;
    }
}

#[derive(Debug, Clone, Copy)]
struct Sample {
    index: usize,
    origin: f32,
    scale: f32,
    reliable_scale: bool,
}

fn median(mut values: Vec<f32>) -> Option<f32> {
    values.sort_by(f32::total_cmp);
    let n = values.len();
    if n == 0 {
        None
    } else {
        Some((values[(n - 1) / 2] + values[n / 2]) * 0.5)
    }
}

fn samples(signs: &[AncientSign], tradition: Tradition) -> Vec<Sample> {
    let face = tradition.face();
    signs
        .iter()
        .enumerate()
        .filter_map(|(index, sign)| {
            if sign.tradition != tradition
                || sign.letter()
                || sign.group.is_none()
                || sign.similarity < 0.73
            {
                return None;
            }
            let b = face.glyph_bounding_box(sign.glyph)?;
            if b.height() <= 0 || b.width() <= 0 {
                return None;
            }
            let height = sign.region.height() as f32;
            let scale = height / f32::from(b.height());
            let sx = sign.region.width() as f32 / f32::from(b.width());
            // O limite inferior mede a origem do desenho, e não o centro da caixa.
            let origin = sign.region.bottom as f32 + f32::from(b.y_min) * scale;
            Some(Sample {
                index,
                origin,
                scale,
                reliable_scale: !sign.trained
                    && height >= 8.
                    && b.height() >= 340
                    && sign.similarity >= 0.78
                    && (0.65..=1.5).contains(&(sx / scale)),
            })
        })
        .collect()
}

fn automatic(samples: &[Sample], tradition: Tradition, gap: f32) -> Option<(f32, f32)> {
    // A escala das figuras pequenas ou deformadas não deve definir o passo.
    let scales: Vec<_> = samples
        .iter()
        .filter(|s| s.reliable_scale)
        .map(|s| s.scale)
        .collect();
    if scales.len() < 3 || samples.len() < 4 {
        return None;
    }
    let scale = median(scales.clone())?;
    let good = scales
        .iter()
        .filter(|&&s| (0.75..=1.33).contains(&(s / scale)))
        .count();
    if good * 4 < scales.len() * 3 {
        return None;
    }
    let face = tradition.face();
    // O passo adotado pelo renderizador é ymax(cl)/4. Obtenha-o do catálogo,
    // sem depender de uma posição Unicode fixa de uma versão da fonte.
    let cl = super::catalog(tradition)
        .iter()
        .find(|p| p.code == "cl")
        .and_then(|p| face.glyph_bounding_box(p.id))?;
    let nominal = scale * f32::from(cl.y_max) / 4.;
    if nominal < 1.5 || !(0.08..=0.6).contains(&(nominal / gap)) {
        return None;
    }
    let mid = median(samples.iter().map(|s| s.origin).collect())?;
    // O recorte binário de um glifo fino pode subestimar o corpo da fonte.
    // Refine o passo pela grade observada, dentro de uma faixa tipográfica
    // plausível. A penalidade impede escolher um submúltiplo arbitrário.
    let mut best_fit: Option<(f32, f32, f32)> = None;
    for k in 82..=148 {
        let step = nominal * k as f32 / 100.;
        if step < 1.5 || !(0.08..=0.6).contains(&(step / gap)) {
            continue;
        }
        let mut best_cluster: Option<(usize, f32, f32)> = None;
        for s in samples {
            let neighbors: Vec<_> = samples
                .iter()
                .filter(|p| (p.origin - s.origin).abs() <= 0.35 * step)
                .map(|p| p.origin)
                .collect();
            let center = median(neighbors.clone())?;
            let distance = (center - mid).abs();
            if best_cluster.is_none_or(|(n, d, _)| {
                neighbors.len() > n || (neighbors.len() == n && distance < d)
            }) {
                best_cluster = Some((neighbors.len(), distance, center));
            }
        }
        let (cluster, _, center) = best_cluster?;
        if cluster < 2 {
            continue;
        }
        let offsets: Vec<_> = samples
            .iter()
            .filter_map(|s| {
                let q = (s.origin - center) / step;
                ((q - q.round()).abs() <= 0.32).then_some(s.origin - q.round() * step)
            })
            .collect();
        if offsets.len() * 4 < samples.len() * 3 {
            continue;
        }
        let center = median(offsets)?;
        let mut matched = 0;
        let mut non_default = 0;
        let mut error = 0.;
        for s in samples {
            let q = (center - s.origin) / step;
            let residual = (q - q.round()).abs();
            error += residual.min(0.4);
            if residual <= 0.26 {
                matched += 1;
                non_default += usize::from(q.round().abs() >= 1.);
            }
        }
        if matched * 4 < samples.len() * 3 || non_default == 0 {
            continue;
        }
        let score = matched as f32 / samples.len() as f32
            - error / samples.len() as f32
            - 0.15 * (step / nominal).ln().abs();
        if best_fit.is_none_or(|(old, _, _)| score > old) {
            best_fit = Some((score, center, step));
        }
    }
    best_fit.map(|(_, center, step)| (center, step))
}

pub(crate) fn infer(signs: &mut [AncientSign], staff: &Staff, mode: NabcHeights) -> usize {
    let mut count = 0;
    if mode == NabcHeights::Off {
        return count;
    }
    for tradition in [Tradition::Gall, Tradition::Laon] {
        if mode == NabcHeights::Novum && tradition == Tradition::Gall {
            continue;
        }
        let samples = samples(signs, tradition);
        let geometry = if mode == NabcHeights::Novum {
            // Calibração tipográfica da faixa superior do Novum (proporções
            // em unidades da entrelinha, sem referência à melodia reconhecida).
            // Se a faixa estiver embaixo, não aplique a calibração desta edição.
            if samples.len() >= 2
                && samples.iter().filter(|s| s.origin < staff.top).count() * 4 >= samples.len() * 3
            {
                Some((staff.top - 1.20 * staff.gap, 0.25 * staff.gap))
            } else {
                None
            }
        } else {
            automatic(&samples, tradition, staff.gap)
        };
        let Some((origin, step)) = geometry else {
            continue;
        };
        for s in samples {
            let delta = origin - s.origin;
            // A discretização e os contornos finos podem deslocar a origem
            // aparente por dois ou três pixels (sobretudo em 24 px de pauta).
            if mode == NabcHeights::Auto && delta.abs() < staff.gap * 0.12 {
                continue;
            }
            let q = delta / step;
            let error = (q - q.round()).abs();
            // Na edição impressa a posição é aproximada; no modo automático,
            // só extrapole quando a variação de altura for bem sustentada.
            let tolerance = if mode == NabcHeights::Novum {
                0.5
            } else {
                0.32
            };
            if error > tolerance {
                continue;
            }
            let Some(&level) = usize::try_from(DEFAULT + q.round() as i32)
                .ok()
                .and_then(|p| PITCHES.get(p))
            else {
                continue;
            };
            let level = char::from(level);
            let sign = &mut signs[s.index];
            if shifted(sign.code, level).is_none() {
                continue;
            }
            sign.height = Some(level);
            sign.height_similarity = Some(1. - error * 2.);
            count += usize::from(level != 'f');
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn height_translation_preserves_compounds_and_additions() {
        assert_eq!(shifted("un", 'd').as_deref(), Some("unhd"));
        assert_eq!(
            shifted("un1ppn1sun2lsa3", 'b').as_deref(),
            Some("un1hbppn1sun2lsa3")
        );
        assert_eq!(shifted("to!pohd", 'h').as_deref(), Some("tohh!po"));
        assert_eq!(shifted("ql!po", 'g').as_deref(), Some("qlhg!pohg"));
        assert_eq!(shifted("cl!cl>1", 'e').as_deref(), Some("clhe!cl>1he"));
        assert_eq!(shifted("to!pohd", 'a'), None);
        assert_eq!(shifted("lsa", 'd'), None);
    }
}
