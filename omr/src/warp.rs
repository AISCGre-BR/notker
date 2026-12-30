//! Retificação vertical de uma página: estima a curvatura e a variação da
//! entrelinha pelas quatro linhas observadas em várias faixas da imagem.
use crate::{Image, Staff, staff};

#[derive(Clone, Debug)]
pub(crate) struct Warp {
    width: usize,
    pub(crate) center: f32,
    shift: [f32; 3],
    scale: [f32; 2],
}

impl Warp {
    /// y na foto original = centro + deslocamento + escala × (y retificado − centro).
    pub(crate) fn at(&self, x: f32) -> (f32, f32) {
        let t = 2. * x / self.width as f32 - 1.;
        let scale = self.scale[0] + self.scale[1] * t;
        let shift = self.shift[0] + t * (self.shift[1] + t * self.shift[2]);
        (scale, self.center * (1. - scale) + shift)
    }

    pub(crate) fn apply(&self, im: &Image) -> Image {
        let mut gray = vec![255; im.gray.len()];
        for x in 0..im.width {
            let (scale, offset) = self.at(x as f32);
            for y in 0..im.height {
                let src = y as f32 * scale + offset;
                let row = src.floor();
                let a = im.ink(x, row as i32) as f32;
                let b = im.ink(x, row as i32 + 1) as f32;
                gray[y * im.width + x] = 255 - (a + (b - a) * (src - row)).round() as u8;
            }
        }
        Image {
            width: im.width,
            height: im.height,
            gray,
            source: None,
        }
    }
}

/// Mínimos quadrados de grau até 2. x normalizado para evitar mau condicionamento.
fn polynomial<const N: usize>(points: &[(f32, f32)]) -> Option<[f32; N]> {
    let mut a = [[0f64; N]; N];
    let mut b = [0f64; N];
    for &(x, y) in points {
        let (x, y) = (f64::from(x), f64::from(y));
        for i in 0..N {
            b[i] += y * x.powi(i as i32);
            for j in 0..N {
                a[i][j] += x.powi((i + j) as i32);
            }
        }
    }
    for i in 0..N {
        let pivot = (i..N).max_by(|&j, &k| a[j][i].abs().total_cmp(&a[k][i].abs()))?;
        a.swap(i, pivot);
        b.swap(i, pivot);
        let v = a[i][i];
        if v.abs() < 1e-8 {
            return None;
        }
        for x in &mut a[i][i..] {
            *x /= v;
        }
        b[i] /= v;
        for j in 0..N {
            if j == i {
                continue;
            }
            let v = a[j][i];
            for k in i..N {
                a[j][k] -= v * a[i][k];
            }
            b[j] -= v * b[i];
        }
    }
    Some(b.map(|v| v as f32))
}

fn value<const N: usize>(c: &[f32; N], x: f32) -> f32 {
    c.iter().rev().fold(0., |v, a| v * x + a)
}

fn correspondence(
    anchor: &[Staff],
    other: &[Staff],
    center: f32,
    width: usize,
) -> Option<(f32, f32)> {
    if anchor.len() != other.len() || anchor.is_empty() {
        return None;
    }
    let mut lines = Vec::with_capacity(4 * anchor.len());
    for (a, b) in anchor.iter().zip(other) {
        if !(0.74..=1.35).contains(&(b.gap / a.gap))
            || (a.top - b.top).abs() > (width as f32 * 0.16).max(a.gap * 1.5)
        {
            return None;
        }
        for i in 0..4 {
            lines.push((
                a.top + i as f32 * a.gap - center,
                b.top + i as f32 * b.gap - center,
            ));
        }
    }
    let fit = polynomial::<2>(&lines)?;
    if !(0.74..=1.35).contains(&fit[1])
        || lines
            .iter()
            .any(|&(x, y)| (value(&fit, x) - y).abs() > anchor[0].gap * 0.15 + 0.7)
    {
        return None;
    }
    Some((fit[0], fit[1]))
}

/// Usa apenas tetragramas que se repetem nas faixas. Não corrige se a
/// deformação não for coerente na largura da página ou quase só inclinação.
pub(crate) fn estimate(im: &Image, strict: bool) -> Option<Warp> {
    if im.width < 120 {
        return None;
    }
    const COUNT: usize = 11;
    let half = (im.width / 26).max(9);
    let strips: Vec<_> = (1..=COUNT)
        .map(|i| {
            let x = i * im.width / (COUNT + 1);
            let staves = staff::detect_range(
                im,
                x.saturating_sub(half),
                (x + half).min(im.width),
                true,
                strict,
            );
            (2. * x as f32 / im.width as f32 - 1., staves)
        })
        .collect();

    let mut best = None;
    for (_, anchor) in &strips {
        if anchor.is_empty() {
            continue;
        }
        let center = anchor.iter().map(|s| s.top + 1.5 * s.gap).sum::<f32>() / anchor.len() as f32;
        let mut samples: Vec<_> = strips
            .iter()
            .filter_map(|(x, staves)| {
                let (shift, scale) = correspondence(anchor, staves, center, im.width)?;
                Some((*x, shift, scale))
            })
            .collect();
        let tolerance = (anchor[0].gap * 0.065).max(0.8);
        if samples.len() < 7 {
            continue;
        }
        // Ensaie também o ajuste sem uma faixa: notas largas ou capitulares
        // podem introduzir uma linha falsa e devem perder o voto.
        let original = samples.clone();
        for skip in 0..=original.len() {
            samples = original
                .iter()
                .enumerate()
                .filter(|(i, _)| *i != skip)
                .map(|(_, p)| *p)
                .collect();
            let shifts: Vec<_> = samples.iter().map(|&(x, s, _)| (x, s)).collect();
            let scales: Vec<_> = samples.iter().map(|&(x, _, s)| (x, s)).collect();
            let Some(shift) = polynomial::<3>(&shifts) else {
                continue;
            };
            let Some(scale) = polynomial::<2>(&scales) else {
                continue;
            };
            let valid: Vec<_> = original
                .iter()
                .filter(|&&(x, s, k)| {
                    (s - value(&shift, x)).abs() <= tolerance
                        && (k - value(&scale, x)).abs() <= 0.025
                })
                .collect();
            if valid.len() < 7 || valid.last()?.0 - valid.first()?.0 < 1.15 {
                continue;
            }
            if shift[2].abs() < 2. && scale[1].abs() < 0.035 {
                continue;
            }
            if !(-0.28..=0.28).contains(&scale[1])
                || ![value(&scale, -1.), value(&scale, 1.)]
                    .iter()
                    .all(|s| (0.72..=1.4).contains(s))
                || shift[1].abs() + shift[2].abs() > im.width as f32 * 0.14
            {
                continue;
            }
            let error: f32 = valid
                .iter()
                .map(|&&(x, s, k)| {
                    (s - value(&shift, x)).abs() / tolerance + (k - value(&scale, x)).abs() / 0.025
                })
                .sum::<f32>()
                / valid.len() as f32;
            // Priorize coerência em muitas faixas e muitas pautas.
            let score = (anchor.len() * valid.len()) as f32 - error;
            if best.as_ref().is_none_or(|(old, _)| score > *old) {
                // Normaliza a deformação ao centro da página para conservar a
                // escala de impressão, sem reamostrar a imagem várias vezes.
                best = Some((
                    score,
                    Warp {
                        width: im.width,
                        center: center + shift[0],
                        shift: [0., shift[1], shift[2]],
                        scale: [1., scale[1] / scale[0]],
                    },
                ));
            }
        }
    }
    best.map(|(_, warp)| warp)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn common_vertical_map_recovers_two_tetragrams() {
        let (w, h) = (600, 420);
        let mut gray = vec![255; w * h];
        for x in 40..w - 20 {
            let t = 2. * x as f32 / w as f32 - 1.;
            // Dois sistemas sujeitos à mesma escala e curvatura.
            for top in [72, 270] {
                for line in 0..4 {
                    let y = (top + 24 * line) as f32;
                    let yy = 210. + (1. + 0.08 * t) * (y - 210.) + 26. * t * t - 5. * t;
                    let yy = yy.round() as usize;
                    gray[yy * w + x] = 15;
                    gray[(yy + 1) * w + x] = 15;
                }
            }
        }
        let im = Image::new(w, h, gray).unwrap();
        let warp = estimate(&im, false)
            .or_else(|| estimate(&im, true))
            .unwrap();
        let rectified = warp.apply(&im);
        let result = staff::detect(&rectified);
        assert_eq!(result.len(), 2);
        for s in result {
            assert!((s.gap - 24.).abs() < 1.);
            assert!(s.right - s.left > w * 4 / 5);
        }
        for y in [72., 144., 270., 342.] {
            for x in [80., 200., 400., 560.] {
                let t = 2. * x / w as f32 - 1.;
                let expected = 210. + (1. + 0.08 * t) * (y - 210.) + 26. * t * t - 5. * t;
                let (scale, offset) = warp.at(x);
                assert!((scale * y + offset - expected).abs() < 2., "{x} {y}");
            }
        }
    }
}
