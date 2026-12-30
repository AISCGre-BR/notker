//! Segunda leitura das figuras duvidosas. Outras impressões desenham o quilisma, a virga e o
//! losango com proporções diferentes das da Greciliae, mas conservam os traços medidos aqui.
use crate::{
    Image, Mark, Staff,
    music::Match,
    templates::{SCALE, templates},
};

/// Acima disto, a figura coincide com a Greciliae e a primeira leitura é mantida.
const CLEAR: f32 = 0.95;
/// Em pautas menores, uma nota tem poucos pixels de largura e as medidas seriam ruído.
const MIN_GAP: f32 = 16.;
const STEPS: [&str; 5] = ["One", "Two", "Three", "Four", "Five"];

struct Page<'a> {
    im: &'a Image,
    s: &'a Staff,
}

impl Page<'_> {
    fn ink(&self, x: usize, y: f32) -> bool {
        self.s.outline(self.im, x, y.round() as i32) >= 98
    }
    fn y(&self, degree: i32) -> f32 {
        self.s.top + (9 - degree) as f32 * self.s.gap / 2.
    }
    fn width(&self, left: usize, right: usize, y: f32) -> f32 {
        (left..right).filter(|&x| self.ink(x, y)).count() as f32
    }
    /// O losango se estreita acima e abaixo do centro. O quadrado, não. Em uma nota sobre a linha,
    /// as pontas do losango saem junto com ela, por isso a medida fica perto das extremidades.
    fn is_diamond(&self, left: usize, right: usize, degree: i32) -> bool {
        let y = self.y(degree);
        let d = if ((right - left) as f32) < 0.52 * self.s.gap {
            0.25
        } else {
            0.2
        } * self.s.gap;
        let ends = self.width(left, right, y - d) + self.width(left, right, y + d);
        ends < 1.64 * self.width(left, right, y)
    }
    /// Inclinação da borda inferior. A do quilisma sobe para a direita.
    fn slant(&self, left: usize, right: usize, degree: i32) -> f32 {
        let y = self.y(degree);
        let margin = (right - left) / 8;
        let (mut n, mut sx, mut sy, mut xx, mut xy) = (0., 0., 0., 0., 0.);
        for x in left + margin..right - margin {
            let edge = (0..(0.6 * self.s.gap) as i32)
                .take_while(|&d| self.ink(x, y + d as f32))
                .count() as f32;
            // Sem tinta no centro não há corpo de nota nesta coluna.
            if edge < 0.1 * self.s.gap {
                continue;
            }
            let x = (x - left) as f32;
            n += 1.;
            sx += x;
            sy += edge;
            xx += x * x;
            xy += x * edge;
        }
        let spread: f32 = n * xx - sx * sx;
        if n < 5. || spread <= 0. {
            return 0.;
        }
        (n * xy - sx * sy) / spread
    }
    fn is_quilisma(&self, left: usize, right: usize, degree: i32) -> bool {
        self.slant(left, right, degree) < -0.17
    }
    /// Haste à direita, com o lado esquerdo vazio.
    fn has_stem(&self, left: usize, right: usize, degree: i32) -> bool {
        let gap = self.s.gap;
        let middle = (left + right) / 2;
        let (from, to) = (self.y(degree) + 0.5 * gap, self.y(degree) + 0.95 * gap);
        (from.ceil() as i32..to as i32).all(|y| {
            let y = y as f32;
            self.width(middle, right + 1, y) > 0. && self.width(left, middle, y) == 0.
        })
    }
    /// Uma cabeça com duas hastes e o vão aberto entre elas, à esquerda da nota final.
    fn is_hollow(&self, left: usize, right: usize, high: i32, low: i32) -> bool {
        // Uma clivis comum tem as duas cabeças lado a lado e é bem mais larga.
        if (right - left) as f32 > 0.85 * self.s.gap {
            return false;
        }
        let x = left + (right - left) * 3 / 10;
        let half = self.y(high) + 0.55 * self.s.gap;
        self.ink(x, self.y(high)) && !self.ink(x, half) && !self.ink(x, self.y(low))
    }
    /// A altura da cabeça no fim da haste direita, ou nada se a haste terminar fina.
    fn tail(&self, left: usize, right: usize, degree: i32) -> Option<i32> {
        let gap = self.s.gap;
        let middle = (left + right) / 2;
        let start = (self.y(degree) + 0.5 * gap).ceil() as i32;
        let (mut sum, mut count) = (0, 0);
        for y in start..(self.y(degree) + 2.2 * gap) as i32 {
            if self.width(middle, right, y as f32) >= 0.22 * gap {
                sum += y;
                count += 1;
            }
        }
        if (count as f32) < 0.15 * gap {
            return None;
        }
        let y = sum as f32 / count as f32;
        Some(9 - ((y - self.s.top) * 2. / gap).round() as i32)
    }
}

fn figure(old: &Mark, left: usize, right: usize, name: &str, degree: i32) -> Option<Mark> {
    let index = templates().iter().position(|t| t.name == name)?;
    Some(Mark {
        left,
        right,
        code: templates()[index].gabc(degree)?,
        similarity: old.similarity,
        matched: Some(Match {
            index,
            center_y: 104 - 8 * degree,
        }),
        signs: vec![],
    })
}

fn review(page: &Page, mark: &Mark) -> Option<Vec<Mark>> {
    if page.s.gap < MIN_GAP
        || mark
            .signs
            .iter()
            .any(|sign| matches!(sign, crate::rhythm::Sign::Stroke { .. }))
        || mark.similarity >= CLEAR
        || mark
            .matched
            .as_ref()
            .is_none_or(|m| templates()[m.index].whole_only)
    {
        return None;
    }
    let (left, right) = (mark.left, mark.right);
    let code = mark.code.trim_end_matches('.');
    let liquescent = code.ends_with('~');
    let degrees: Vec<i32> = code
        .trim_end_matches('~')
        .bytes()
        .filter(|&c| c != b'w')
        .map(|c| {
            let c = c.to_ascii_lowercase();
            SCALE.iter().position(|&s| s == c).map(|i| i as i32)
        })
        .collect::<Option<_>>()?;
    let make = |name: &str, degree| figure(mark, left, right, name, degree);
    let wavy = code.contains('w');
    match degrees[..] {
        // Mal reconhecida, a clivis liquescente pode passar por um pes com quilisma.
        [a, b] if mark.similarity < 0.75 && page.is_hollow(left, right, a.max(b), a.min(b)) => {
            let high = a.max(b);
            let step = high - page.tail(left, right, high)? - 1;
            let step = STEPS.get(usize::try_from(step).ok()?)?;
            Some(vec![make(&format!("Flexus{step}Deminutus"), high)?])
        }
        _ if wavy => None,
        [a] => {
            let name = if page.is_quilisma(left, right, a) {
                "Quilisma"
            } else if page.is_diamond(left, right, a) {
                "DescendensPunctumInclinatum"
            } else if page.has_stem(left, right, a) {
                "Virga"
            } else {
                "Punctum"
            };
            Some(vec![make(name, a)?])
        }
        [a, b] if liquescent && b < a => match page.tail(left, right, a) {
            None => Some(vec![make("Virga", a)?]),
            Some(end) => {
                let step = STEPS.get(usize::try_from(a - end - 1).ok()?)?;
                Some(vec![make(&format!("Flexus{step}Deminutus"), a)?])
            }
        },
        [a, b] if !liquescent && b > a && page.is_quilisma(left, right, a) => {
            let step = STEPS.get((b - a - 1) as usize)?;
            Some(vec![make(&format!("QuilismaPes{step}Nothing"), a)?])
        }
        // Uma nota encostada em um pes com quilisma tem o contorno de um scandicus.
        [a, b, c] if a < b && b < c => {
            let cut = right.checked_sub((0.56 * page.s.gap) as usize)?;
            if cut <= left || !page.is_quilisma(cut, right, b) {
                return None;
            }
            let step = STEPS.get((c - b - 1) as usize)?;
            Some(vec![
                figure(mark, left, cut, "Punctum", a)?,
                figure(mark, cut, right, &format!("QuilismaPes{step}Nothing"), b)?,
            ])
        }
        _ => None,
    }
}

/// Uma barra entre parênteses é lida como três traços curtos e próximos.
fn join_parentheses(marks: &mut Vec<Mark>, gap: f32) {
    let mut i = 0;
    while i + 2 < marks.len() {
        let [a, b, c] = &marks[i..i + 3] else { break };
        let near = |x: &Mark, y: &Mark| y.middle() - x.middle() < 0.65 * gap;
        if a.code == "," && b.code == "," && c.code == "," && near(a, b) && near(b, c) {
            let left = a.left;
            let right = c.right;
            marks[i + 1].code = ",?".into();
            marks[i + 1].left = left;
            marks[i + 1].right = right;
            marks.remove(i + 2);
            marks.remove(i);
        }
        i += 1;
    }
}

pub(crate) fn refine(im: &Image, s: &Staff, marks: &mut Vec<Mark>) {
    let page = Page { im, s };
    let mut list = Vec::with_capacity(marks.len());
    for mark in marks.drain(..) {
        match review(&page, &mark) {
            Some(mut new) => {
                if let Some(last) = new.last_mut()
                    && !mark.signs.is_empty()
                {
                    last.code.extend(std::iter::repeat_n('.', mark.signs.len()));
                    last.signs = mark.signs;
                }
                list.extend(new);
            }
            None => list.push(mark),
        }
    }
    join_parentheses(&mut list, s.gap);
    *marks = list;
}
