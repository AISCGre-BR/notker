use crate::Image;

const MARGIN: f32 = 0.07;

#[derive(Debug, Clone)]
pub struct Staff {
    /// Coordenadas em pixels após corrigir a inclinação. A borda direita é exclusiva.
    pub left: usize,
    pub right: usize,
    pub top: f32,
    pub gap: f32,
    pub(crate) bands: [(i32, i32); 4],
}

impl Staff {
    pub(crate) fn clean(&self, image: &Image, x: usize, y: i32) -> u8 {
        self.without_lines(image, x, y, (self.gap * MARGIN) as i32)
    }

    /// Retira só as linhas, sem aparar o contorno das notas. Serve para medir uma figura já isolada.
    pub(crate) fn outline(&self, image: &Image, x: usize, y: i32) -> u8 {
        self.without_lines(image, x, y, 0)
    }

    fn without_lines(&self, image: &Image, x: usize, y: i32, margin: i32) -> u8 {
        // Reconstitui a tinta que cruza uma linha, inclusive a haste de uma virga. Em imagens maiores,
        // a linha é irregular: junto dela, só conta a tinta que continua além da margem.
        for &(a, b) in &self.bands {
            let (above, below) = (a - margin - 1, b + margin + 1);
            if y > above && y < below {
                let (up, down) = (image.ink(x, above), image.ink(x, below));
                return if y < a {
                    image.ink(x, y).min(up)
                } else if y > b {
                    image.ink(x, y).min(down)
                } else {
                    up.min(down)
                };
            }
        }
        image.ink(x, y)
    }
}

struct Band {
    y: f32,
    a: i32,
    b: i32,
    left: usize,
    right: usize,
}

// Projeção horizontal. Juntamos as fileiras da mesma linha antes de procurar
// quartetos equidistantes. O centro ponderado admite linhas entre dois pixels.
pub(crate) fn detect(im: &Image) -> Vec<Staff> {
    detect_range(im, 0, im.width, false, false)
}

/// Em faixas estreitas exigimos uma linha longa em relação à faixa, não à página.
pub(crate) fn detect_range(
    im: &Image,
    x0: usize,
    x1: usize,
    local: bool,
    strict: bool,
) -> Vec<Staff> {
    let width = x1 - x0;
    let mut bands = vec![];
    let mut rows = im
        .gray
        .chunks_exact(im.width)
        .enumerate()
        .map(|(y, row)| {
            let mut weight = 0usize;
            let mut left = im.width;
            let mut right = 0;
            let mut count = 0;
            for (x, &gray) in row[x0..x1].iter().enumerate() {
                let x = x + x0;
                if gray < 222 {
                    left = left.min(x);
                    right = x + 1;
                    count += 1;
                    weight += usize::from(255 - gray);
                }
            }
            (
                y as i32,
                if if local && strict {
                    count * 3 >= width * 2
                } else {
                    count * if local { 4 } else { 3 } >= width
                } {
                    weight
                } else {
                    0
                },
                left,
                right,
            )
        })
        .peekable();
    while let Some((a, mut weight, mut left, mut right)) = rows.next() {
        if weight == 0 {
            continue;
        }
        let mut b = a;
        let mut sum = a as f64 * weight as f64;
        while let Some((y, w, l, r)) = rows.next_if(|r| r.1 > 0) {
            b = y;
            left = left.min(l);
            right = right.max(r);
            weight += w;
            sum += y as f64 * w as f64;
        }
        bands.push(Band {
            y: (sum / weight as f64) as f32,
            a,
            b,
            left,
            right,
        });
    }
    let mut found = vec![];
    let mut i = 0;
    while i + 4 <= bands.len() {
        let lines = &bands[i..i + 4];
        let gap = (lines[3].y - lines[0].y) / 3.;
        let left = lines.iter().map(|l| l.left).max().unwrap();
        let right = lines.iter().map(|l| l.right).min().unwrap();
        // Uma pauta moderna de cinco linhas não é um tetragrama.
        let neighbor = |line: &Band| {
            ((line.y - lines[0].y + gap)
                .abs()
                .min((line.y - lines[3].y - gap).abs()))
                <= 0.09 * gap + 0.55
        };
        let fifth = (i > 0 && neighbor(&bands[i - 1])) || bands.get(i + 4).is_some_and(neighbor);
        if !fifth
            && gap >= 6.
            && right.saturating_sub(left) as f32
                >= if local { width as f32 * 0.65 } else { gap * 5. }
            && lines.iter().enumerate().all(|(n, l)| {
                (l.y - lines[0].y - n as f32 * gap).abs() <= 0.09 * gap + 0.55
                    && ((l.b - l.a) as f32) < gap * 0.32
            })
        {
            found.push(Staff {
                left,
                right,
                top: lines[0].y,
                gap,
                bands: std::array::from_fn(|k| (lines[k].a, lines[k].b)),
            });
            i += 4;
        } else {
            i += 1
        }
    }
    found
}

/// Se a busca horizontal não encontrar pautas, procura uma inclinação comum
/// às linhas. Conta transições para tinta em colunas amostradas. As bordas
/// de quatro linhas longas precisam votar na mesma direção.
pub(crate) fn straighten(im: &Image) -> Option<(Image, f32)> {
    let stride = im.width.div_ceil(192);
    let mut points = Vec::new();
    for x in (0..im.width).step_by(stride) {
        let mut dark = false;
        for y in 0..im.height as i32 {
            let now = im.ink(x, y) > 65;
            if now && !dark {
                points.push((x as f32, y))
            }
            dark = now;
        }
    }
    let samples = im.width.div_ceil(stride);
    if points.len() < samples || points.len() > samples * 800 {
        return None;
    }
    let margin = (im.width as f32 * 0.115).ceil() as i32 + 3;
    let mut hist = vec![0usize; im.height + 2 * margin as usize];
    let mut vote = |slope: f32| {
        hist.fill(0);
        for &(x, y) in &points {
            let row = y + margin - (x * slope).round() as i32;
            if let Some(bin) = hist.get_mut(row as usize) {
                *bin += 1;
            }
        }
        hist.iter()
            .map(|&v| v.saturating_sub(samples / 7).pow(2) as u64)
            .sum::<u64>()
    };
    let steps = im.width.min(1600) as f32;
    let limit = (steps * 0.105).floor() as i32;
    let mut score = vote(0.);
    let mut slope = 0.;
    for i in -limit..=limit {
        let angle = i as f32 / steps;
        let value = vote(angle);
        if value > score {
            score = value;
            slope = angle;
        }
    }
    if slope == 0. || score == 0 {
        return None;
    }
    let coarse = slope;
    for i in -5..=5 {
        let angle = coarse + i as f32 / (steps * 6.);
        let value = vote(angle);
        if value > score {
            score = value;
            slope = angle;
        }
    }
    Some((correct(im, slope), slope))
}

pub(crate) fn correct(im: &Image, slope: f32) -> Image {
    let mut gray = vec![255; im.gray.len()];
    for x in 0..im.width {
        let dy = (x as f32 - im.width as f32 / 2.) * slope;
        let offset = dy.floor() as i32;
        let fraction = dy - dy.floor();
        for y in 0..im.height {
            let row = y as i32 + offset;
            let a = im.ink(x, row) as f32;
            let b = im.ink(x, row + 1) as f32;
            gray[y * im.width + x] = 255 - (a + (b - a) * fraction).round() as u8;
        }
    }
    Image {
        width: im.width,
        height: im.height,
        gray,
        source: None,
    }
}

/// Pontuação geométrica: extensão útil de linhas, penalizando bandas espessas.
pub(crate) fn quality(staves: &[Staff]) -> f32 {
    staves
        .iter()
        .map(|s| {
            let thickness =
                s.bands.iter().map(|&(a, b)| (b - a) as f32).sum::<f32>() / (4. * s.gap);
            s.right.saturating_sub(s.left) as f32 / (1. + 3. * thickness)
        })
        .sum()
}
