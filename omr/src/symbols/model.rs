//! Classificador por vizinho mais próximo, complementar às fontes.
use super::{Mask, Pattern, Shape, Tradition, area, catalog, expand};
use crate::{Image, Region};
use std::fmt::Write;

#[derive(Debug, Default)]
pub struct NabcModel {
    patterns: [Vec<Pattern>; 2],
}

impl NabcModel {
    fn samples(&self, t: Tradition) -> &[Pattern] {
        &self.patterns[usize::from(t == Tradition::Laon)]
    }

    /// As coordenadas da anotação estão na imagem original. Cada exemplo
    /// identifica uma figura completa ou uma letra significativa isolada.
    pub fn learn(
        &mut self,
        im: &Image,
        t: Tradition,
        code: &str,
        gap: f32,
        r: Region,
    ) -> Result<(), String> {
        if r.right > im.width
            || r.bottom > im.height
            || r.left >= r.right
            || r.top >= r.bottom
            || !gap.is_finite()
            || gap < 1.
        {
            return Err("Região ou entrelinha inválida.".into());
        }
        let r = super::trim(im, r, r.left, r.right).ok_or("Região sem tinta.")?;
        self.add(
            t,
            code,
            r.width().max(r.height()) as f32 / gap,
            Shape::from_image(im, r),
        )
    }

    fn add(&mut self, t: Tradition, code: &str, extent: f32, shape: Shape) -> Result<(), String> {
        let template = catalog(t)
            .iter()
            .find(|p| p.code == code)
            .ok_or_else(|| format!("Código desconhecido em {}: {code}", t.label()))?;
        if !(0.1..=3.5).contains(&extent)
            || !(0.01..=100.).contains(&shape.ratio)
            || shape.size == 0
        {
            return Err("Amostra NABC inválida.".into());
        }
        self.patterns[usize::from(t == Tradition::Laon)].push(Pattern {
            code: template.code,
            id: template.id,
            extent,
            shape,
        });
        Ok(())
    }

    pub(super) fn predict(
        &self,
        t: Tradition,
        source: &Shape,
        extent: f32,
    ) -> Option<(&Pattern, f32)> {
        let mut best = 0.72;
        let mut matched = None;
        for p in self.samples(t) {
            let delta = (extent / p.extent).ln().abs();
            if delta > 0.45 {
                continue;
            }
            let score = source.similarity(&p.shape) - 0.12 * delta;
            if score > best {
                best = score;
                matched = Some((p, score));
            }
        }
        matched
    }

    /// Um registro por exemplo, sem nome do arquivo ou coordenadas na página.
    pub fn encode(&self) -> String {
        let mut out = String::from("notker-nabc-1\n");
        for (i, list) in self.patterns.iter().enumerate() {
            for p in list {
                let _ = write!(out, "{i} {} {} {} ", p.code, p.extent, p.shape.ratio);
                for col in p.shape.bits {
                    let _ = write!(out, "{col:08x}");
                }
                out.push('\n');
            }
        }
        out
    }

    pub fn decode(data: &str) -> Result<Self, String> {
        let mut lines = data.lines();
        if lines.next() != Some("notker-nabc-1") {
            return Err("Formato de modelo NABC desconhecido.".into());
        }
        let mut model = Self::default();
        for (i, line) in lines.enumerate() {
            let error = || format!("Modelo NABC inválido na linha {}.", i + 2);
            let mut fields = line.split_ascii_whitespace();
            let t = match fields.next() {
                Some("0") => Tradition::Gall,
                Some("1") => Tradition::Laon,
                _ => return Err(error()),
            };
            let code = fields.next().ok_or_else(error)?;
            let extent = fields
                .next()
                .and_then(|s| s.parse().ok())
                .ok_or_else(error)?;
            let ratio = fields
                .next()
                .and_then(|s| s.parse().ok())
                .ok_or_else(error)?;
            let raw = fields.next().ok_or_else(error)?;
            if raw.len() != 256 || !raw.is_ascii() || fields.next().is_some() {
                return Err(error());
            }
            let mut bits: Mask = [0; 32];
            for (j, col) in bits.iter_mut().enumerate() {
                *col = u32::from_str_radix(&raw[j * 8..j * 8 + 8], 16).map_err(|_| error())?;
            }
            model.add(
                t,
                code,
                extent,
                Shape {
                    bits,
                    spread: expand(&bits),
                    ratio,
                    size: area(&bits),
                },
            )?;
        }
        Ok(model)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn learns_a_label_and_keeps_traditions_separate() {
        let mut im = Image::new(40, 40, vec![255; 1600]).unwrap();
        let r = Region {
            left: 8,
            top: 8,
            right: 24,
            bottom: 12,
        };
        let mut model = NabcModel::default();
        assert!(model.learn(&im, Tradition::Gall, "ta", 25., r).is_err());
        for y in r.top..r.bottom {
            im.gray[y * 40 + r.left..y * 40 + r.right].fill(0);
        }
        assert!(model.learn(&im, Tradition::Gall, "?", 25., r).is_err());
        model.learn(&im, Tradition::Gall, "ta", 25., r).unwrap();
        let model = NabcModel::decode(&model.encode()).unwrap();
        let shape = Shape::from_image(&im, r);
        let (matched, score) = model.predict(Tradition::Gall, &shape, 0.64).unwrap();
        assert_eq!(matched.code, "ta");
        assert!(score > 0.99);
        assert!(model.predict(Tradition::Laon, &shape, 0.64).is_none());
        assert!(model.predict(Tradition::Gall, &shape, 2.).is_none());
    }

    #[test]
    fn loads_novum_and_rejects_invalid_data() {
        let data = include_str!("../../data/novum.model");
        assert_eq!(NabcModel::decode(data).unwrap().encode(), data);
        assert!(NabcModel::decode("notker-nabc-1\n0 ta 1 1 ff").is_err());
        assert!(NabcModel::decode(&data.replacen("0 vi ", "0 unknown ", 1)).is_err());
    }
}
