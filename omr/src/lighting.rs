//! Estima a superfície do papel por quantis locais, sem binarizar a imagem.
use crate::Image;

/// Interpola o nível do papel em uma malha de células. O quantil alto rejeita
/// a tinta mesmo na presença de pautas e texto; a imagem permanece em cinza.
pub(crate) fn normalize(im: &Image) -> Option<Image> {
    let size = (im.width.min(im.height) / 12).clamp(24, 120);
    let nx = im.width.div_ceil(size);
    let ny = im.height.div_ceil(size);
    let mut levels = Vec::with_capacity(nx * ny);
    for j in 0..ny {
        for i in 0..nx {
            // Células de largura uniforme inclusive junto às bordas.
            let x0 = i * im.width / nx;
            let x1 = (i + 1) * im.width / nx;
            let y0 = j * im.height / ny;
            let y1 = (j + 1) * im.height / ny;
            let mut hist = [0usize; 256];
            let mut count = 0;
            let stride = ((x1 - x0).min(y1 - y0) / 24).max(1);
            for y in (y0..y1).step_by(stride) {
                for x in (x0..x1).step_by(stride) {
                    hist[im.gray[y * im.width + x] as usize] += 1;
                    count += 1;
                }
            }
            let mut sum = 0;
            let level = hist.iter().position(|&n| {
                sum += n;
                sum * 100 >= count * 85
            })?;
            levels.push(level as u8);
        }
    }
    let mut sorted = levels.clone();
    sorted.sort_unstable();
    let low = sorted[sorted.len() / 10];
    // Preserve digitalizações adequadamente iluminadas pixel a pixel.
    if low >= 218 || low < 55 {
        return None;
    }
    // Rejeite células dominadas por tinta, bordas pretas ou elementos gráficos.
    // Uma estimativa demasiado escura localmente não deve apagar os símbolos.
    let mut paper = levels.clone();
    for j in 0..ny {
        for i in 0..nx {
            let mut neighbors = Vec::with_capacity(9);
            for y in j.saturating_sub(1)..=(j + 1).min(ny - 1) {
                for x in i.saturating_sub(1)..=(i + 1).min(nx - 1) {
                    neighbors.push(levels[y * nx + x]);
                }
            }
            neighbors.sort_unstable();
            paper[j * nx + i] = levels[j * nx + i]
                .max(neighbors[neighbors.len() / 2].saturating_sub(18))
                .max(60);
        }
    }
    let axis = |p: usize, extent: usize, cells: usize| {
        let v =
            ((p as f32 + 0.5) * cells as f32 / extent as f32 - 0.5).clamp(0., (cells - 1) as f32);
        let a = v.floor() as usize;
        (a, (a + 1).min(cells - 1), v.fract())
    };
    let xs: Vec<_> = (0..im.width).map(|x| axis(x, im.width, nx)).collect();
    let mut gray = Vec::with_capacity(im.gray.len());
    for y in 0..im.height {
        let (a, b, frac) = axis(y, im.height, ny);
        for (x, &(l, r, t)) in xs.iter().enumerate() {
            let mix = |row| {
                f32::from(paper[row * nx + l]) * (1. - t) + f32::from(paper[row * nx + r]) * t
            };
            let bg = mix(a) * (1. - frac) + mix(b) * frac;
            // Não amplifique ruído mínimo no papel. Não use limiar duro:
            // antialiasing e traços tênues são importantes para os moldes.
            let pixel = f32::from(im.gray[y * im.width + x]);
            gray.push((pixel * 255. / bg).round().min(255.) as u8);
        }
    }
    Some(Image {
        width: im.width,
        height: im.height,
        gray,
        source: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uniform_dark_paper_preserves_thin_ink() {
        let mut gray = vec![170; 240 * 180];
        for x in 20..220 {
            gray[60 * 240 + x] = 85;
        }
        let im = Image::new(240, 180, gray).unwrap();
        let page = normalize(&im).unwrap();
        assert_eq!(page.gray[20], 255);
        assert_eq!(page.gray[60 * 240 + 100], 128);
    }

    #[test]
    fn white_paper_is_unchanged() {
        let mut gray = vec![255; 240 * 180];
        gray[60 * 240..61 * 240].fill(0);
        assert!(normalize(&Image::new(240, 180, gray).unwrap()).is_none());
    }
}
