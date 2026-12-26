//! Retirada em lote dos sinais acrescentados pelas edições modernas: episemas,
//! ictus, pontos mora, indicações de repetição (ij., iij.) e asteriscos.
use notker::music::{Boundary, Division, Event, Mark, Score};
use serde::Deserialize;

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Clean {
    /// Episemas horizontais, com os ajustes de altura que dependem deles.
    pub episemas: bool,
    /// Só as alturas manuais: [oh:h], [uh:l], [ll:1] e [hl:1].
    pub heights: bool,
    pub ictus: bool,
    pub moras: bool,
    pub repeats: bool,
    pub stars: bool,
    /// Quebra de linha a pôr depois das barras duplas: `z` estica a pauta e `Z` não.
    pub breaks: Option<char>,
}

/// Devolve quantos sinais foram retirados.
pub fn clean(score: &mut Score, options: Clean) -> usize {
    let mut count = match options.breaks {
        Some(kind @ ('z' | 'Z')) => break_after_double_bars(score, kind == 'Z'),
        _ => 0,
    };
    for event in score
        .groups
        .iter_mut()
        .flat_map(|g| &mut g.segments)
        .flat_map(|s| &mut s.events)
    {
        if let Event::Note(note) = event {
            let before = note.marks.len();
            note.marks.retain(|mark| match mark {
                Mark::HorizontalEpisema(_) => !options.episemas,
                Mark::VerticalEpisema(_) => !options.ictus,
                Mark::Mora(_) => !options.moras,
                _ => true,
            });
            count += before - note.marks.len();
        }
    }
    for segment in score.groups.iter_mut().flat_map(|g| &mut g.segments) {
        let before = segment.events.len();
        segment.events.retain(|event| match event {
            Event::Directive(_) => !(options.episemas || options.heights) || !is_height(event),
            // Escrito depois de uma diretiva, o sinal fica sem nota: `g[oh:h].`
            Event::Opaque(text) => !match text.chars().next() {
                Some('_') => options.episemas,
                Some('\'') => options.ictus,
                Some('.') => options.moras,
                _ => false,
            },
            _ => true,
        });
        count += before - segment.events.len();
    }
    if !options.repeats && !options.stars {
        return count;
    }
    let mut i = 0;
    while i < score.groups.len() {
        let group = &mut score.groups[i];
        let joined = group.before == Boundary::Continue;
        let found = group
            .lyric
            .as_deref()
            .and_then(|text| clean_lyric(text, joined, options));
        if let Some((text, removed)) = found {
            count += removed;
            group.lyric = (!text.is_empty()).then_some(text);
            if drop_empty(score, i) {
                continue;
            }
        }
        i += 1;
    }
    count
}

/// Tira o grupo que ficou sem letra, música e comentários.
pub fn drop_empty(score: &mut Score, index: usize) -> bool {
    let empty = score.groups.get(index).is_some_and(|group| {
        group.lyric.is_none()
            && group.comments.is_empty()
            && !group.has_nabc()
            && group.segments.iter().all(|s| s.events.is_empty())
    });
    if empty {
        let before = score.groups.remove(index).before;
        if let Some(next) = score.groups.get_mut(index)
            && next.before == Boundary::Continue
        {
            next.before = before;
        }
    }
    empty
}

/// Começa outra pauta depois de cada barra dupla que tenha música em seguida.
/// Onde já há uma quebra, nada muda.
fn break_after_double_bars(score: &mut Score, ragged: bool) -> usize {
    let mut places = Vec::new();
    let mut bar = None;
    for (g, group) in score.groups.iter().enumerate() {
        for (s, segment) in group.segments.iter().enumerate() {
            for (e, event) in segment.events.iter().enumerate() {
                match event {
                    Event::Division(Division::Finalis) => bar = Some((g, s, e + 1)),
                    Event::Break { .. } => bar = None,
                    Event::Note(_) => places.extend(bar.take()),
                    _ => (),
                }
            }
        }
    }
    // De trás para a frente, as posições anteriores continuam valendo.
    for &(g, s, e) in places.iter().rev() {
        let event = Event::Break {
            ragged,
            custos: None,
        };
        score.groups[g].segments[s].events.insert(e, event);
    }
    places.len()
}

pub fn is_height(event: &Event) -> bool {
    let Event::Directive(text) = event else {
        return false;
    };
    ["[oh", "[uh", "[ll", "[hl"].iter().any(|prefix| {
        text.strip_prefix(prefix)
            .is_some_and(|rest| rest.starts_with([':', ']']))
    })
}

#[derive(Clone, Debug, PartialEq)]
enum Token {
    Char(char),
    /// Marca de texto, sem os sinais < e >.
    Tag(String),
    Brace(char),
    Special(String),
    Verbatim(String),
    Escaped(char),
}

fn tokens(text: &str) -> Vec<Token> {
    let mut found = Vec::new();
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        if c == '<'
            && let Some(end) = rest.find('>')
        {
            let name = &rest[1..end];
            let enclosed = |close: &str| rest[end + 1..].find(close).map(|n| end + 1 + n);
            let (token, length) = if name == "sp"
                && let Some(close) = enclosed("</sp>")
            {
                (Token::Special(rest[end + 1..close].into()), close + 5)
            } else if name == "v"
                && let Some(close) = enclosed("</v>")
            {
                (Token::Verbatim(rest[end + 1..close].into()), close + 4)
            } else {
                (Token::Tag(name.into()), end + 1)
            };
            found.push(token);
            rest = &rest[length..];
            continue;
        }
        rest = &rest[c.len_utf8()..];
        found.push(match (c, rest.chars().next()) {
            ('$', Some(next)) => {
                rest = &rest[next.len_utf8()..];
                Token::Escaped(next)
            }
            ('{' | '}', _) => Token::Brace(c),
            _ => Token::Char(c),
        });
    }
    found
}

fn join(tokens: &[Token]) -> String {
    tokens.iter().fold(String::new(), |mut text, token| {
        match token {
            Token::Char(c) | Token::Brace(c) => text.push(*c),
            Token::Tag(name) => text += &format!("<{name}>"),
            Token::Special(name) => text += &format!("<sp>{name}</sp>"),
            Token::Verbatim(tex) => text += &format!("<v>{tex}</v>"),
            Token::Escaped(c) => {
                text.push('$');
                text.push(*c);
            }
        }
        text
    })
}

/// O texto de um trecho TeX sem os comandos, como `\emph{iij.}`.
fn printed(tex: &str) -> String {
    let mut text = String::new();
    let mut rest = tex.replace("{red}", "").replace("{black}", "");
    while let Some(at) = rest.find('\\') {
        text += &rest[..at];
        let tail = rest[at + 1..].trim_start_matches(|c: char| c.is_ascii_alphabetic());
        rest = tail.into();
    }
    (text + &rest).replace(['{', '}', '$', ' ', '~'], "")
}

fn is_star(tex: &str) -> bool {
    let text = printed(tex);
    let command = ["\\greheightstar", "\\gresixstar", "\\star", "\\GreStar"]
        .iter()
        .any(|name| tex.contains(name));
    text.chars().all(|c| c == '*') && (command || !text.is_empty())
}

fn is_repeat(text: &str) -> bool {
    let text = text.strip_suffix('.').unwrap_or(text).to_lowercase();
    text.strip_suffix('j')
        .is_some_and(|i| !i.is_empty() && i.chars().all(|c| c == 'i'))
}

fn clean_lyric(source: &str, joined: bool, options: Clean) -> Option<(String, usize)> {
    let mut tokens = tokens(source);
    let mut drop = vec![false; tokens.len()];
    let mut count = 0;
    for (token, drop) in tokens.iter().zip(&mut drop) {
        *drop = match token {
            Token::Char('*') => options.stars,
            Token::Special(name) => options.stars && name.trim() == "*",
            Token::Verbatim(tex) => {
                options.stars && is_star(tex) || options.repeats && is_repeat(&printed(tex))
            }
            _ => false,
        };
        count += usize::from(*drop);
    }
    if options.repeats {
        let chars: Vec<(usize, char)> = tokens
            .iter()
            .enumerate()
            .filter_map(|(i, t)| match t {
                Token::Char(c) => Some((i, *c)),
                _ => None,
            })
            .collect();
        let mut at = 0;
        while at < chars.len() {
            let Some(length) = repeat_length(&chars, at, joined) else {
                at += 1;
                continue;
            };
            for &(i, _) in &chars[at..at + length] {
                drop[i] = true;
            }
            count += 1;
            at += length;
        }
    }
    if count == 0 {
        return None;
    }
    let mut dropped = drop.iter();
    tokens.retain(|_| !dropped.next().unwrap());
    remove_empty_pairs(&mut tokens);
    // Um asterisco afastado com espaços rígidos não deixa os espaços para trás.
    let visible = tokens
        .iter()
        .any(|t| !matches!(t, Token::Char('~' | ' ') | Token::Tag(_) | Token::Brace(_)));
    if !visible {
        tokens.retain(|t| matches!(t, Token::Tag(name) if name != "clear"));
    }
    let mut text = join(&tokens);
    while text.contains("  ") {
        text = text.replace("  ", " ");
    }
    Some((text.trim().into(), count))
}

/// Tamanho de "ij.", "iij." ou "ij" nesta posição. Sem o ponto, a grafia pode
/// ser o fim de uma palavra (fílij) e só vale quando está solta.
fn repeat_length(chars: &[(usize, char)], at: usize, joined: bool) -> Option<usize> {
    let letter = |n: usize| chars.get(n).map(|&(_, c)| c.to_ascii_lowercase());
    let mut end = at;
    while letter(end) == Some('i') {
        end += 1;
    }
    if end == at || letter(end) != Some('j') {
        return None;
    }
    end += 1;
    let dot = letter(end) == Some('.');
    let previous = at.checked_sub(1).map(|n| chars[n]);
    let glued = previous.is_some_and(|(_, c)| c.is_alphabetic());
    // Uma marca entre a palavra e a indicação também as separa: "son<i>ij.</i>".
    let marked = previous.is_some_and(|(i, _)| i + 1 < chars[at].0);
    let loose = if dot {
        !glued || marked
    } else {
        !glued && !(joined && previous.is_none()) && !letter(end).is_some_and(char::is_alphabetic)
    };
    loose.then_some(end + usize::from(dot) - at)
}

fn remove_empty_pairs(tokens: &mut Vec<Token>) {
    const PAIRED: [&str; 9] = ["i", "b", "c", "e", "ul", "sc", "tt", "alt", "clear"];
    let mut i = 0;
    while i < tokens.len() {
        let mut end = i + 1;
        while matches!(tokens.get(end), Some(Token::Char(' ' | '~'))) {
            end += 1;
        }
        let empty = match (&tokens[i], tokens.get(end)) {
            (Token::Brace('{'), Some(Token::Brace('}'))) => true,
            (Token::Tag(open), Some(Token::Tag(close))) => {
                PAIRED.contains(&open.as_str()) && close.strip_prefix('/') == Some(open)
            }
            _ => false,
        };
        if empty {
            tokens.drain(i..=end);
            // A retirada pode esvaziar a marca que envolvia esta.
            i = 0;
        } else {
            i += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use notker::document::{Format, Revision};

    const ALL: Clean = Clean {
        episemas: true,
        heights: true,
        ictus: true,
        moras: true,
        repeats: true,
        stars: true,
        breaks: None,
    };

    fn run(source: &str, options: Clean) -> (String, usize) {
        let mut revision = Revision::parse(Format::Gabc, source).unwrap();
        let count = clean(revision.document.scores_mut().next().unwrap(), options);
        (revision.gabc_source(0).unwrap(), count)
    }

    #[test]
    fn removes_only_the_chosen_signs() {
        let source = "%%\n(c4) Ky(g_[oh:h]h'i.)ri(h_0g..[uh:l]) *(,) e(hr1g~) (::)";
        let only = |options| run(source, options).0;
        assert_eq!(
            only(Clean {
                episemas: true,
                ..Clean::default()
            }),
            "%%\n(c4) Ky(gh'i.)ri(hg..) *(,) e(hr1g~) (::)"
        );
        assert_eq!(
            only(Clean {
                heights: true,
                ..Clean::default()
            }),
            "%%\n(c4) Ky(g_h'i.)ri(h_0g..) *(,) e(hr1g~) (::)"
        );
        assert_eq!(
            only(Clean {
                ictus: true,
                moras: true,
                ..Clean::default()
            }),
            "%%\n(c4) Ky(g_[oh:h]hi)ri(h_0g[uh:l]) *(,) e(hr1g~) (::)"
        );
        assert_eq!(
            run(source, ALL).0,
            "%%\n(c4) Ky(ghi)ri(hg) (,) e(hr1g~) (::)"
        );
        assert_eq!(run(source, Clean::default()), (source.into(), 0));
        assert_eq!(run("%%\n(c4) A(g_[oh:h].h)", ALL).0, "%%\n(c4) A(gh)");
    }

    #[test]
    fn double_bars_start_a_new_staff_once() {
        let breaks = |kind| Clean {
            breaks: Some(kind),
            ..Clean::default()
        };
        let source =
            "%%\n(c4) A(g) (::) <i>Ps.</i>(::) Be(h) (::) (z) a(g) (:) tus(h) (::c3) e(g) (::) *()";
        let broken = "%%\n(c4) A(g) (::) <i>Ps.</i>(::Z) Be(h) (::) (z) a(g) (:) tus(h) (::Zc3) e(g) (::) *()";
        assert_eq!(run(source, breaks('Z')), (broken.into(), 2));
        assert_eq!(run(broken, breaks('z')), (broken.into(), 0));
        assert_eq!(run(source, breaks('x')), (source.into(), 0));
        for (text, expected) in [("null", None), ("\"z\"", Some('z'))] {
            let options: Clean = serde_json::from_str(&format!("{{\"breaks\":{text}}}")).unwrap();
            assert_eq!(options.breaks, expected);
        }
    }

    #[test]
    fn repeats_and_stars_leave_words_and_bars() {
        for (lyric, expected) in [
            ("<i>ij.</i>", ""),
            ("* <i>ij.</i>", ""),
            ("{*} <i>iij.</i>", ""),
            ("<i>{ij.}</i>", ""),
            ("{<i>ij.</i>}", ""),
            ("<c><i>ij.</i></c>", ""),
            ("<i>ij</i>.", ""),
            ("ij", ""),
            ("<clear>ij", ""),
            ("<clear>*", ""),
            ("<v>\\emph{iij.}</v>", ""),
            ("<v>\\greheightstar</v>", ""),
            ("<v>\\ensuremath{\\star}</v>", ""),
            ("<v>\\textcolor{red}{*}</v>", ""),
            ("<v>\\color{red}*\\color{black}</v>", ""),
            ("<c><sp>*</sp></c>", ""),
            ("~~~~~*", ""),
            ("<alt>ij.</alt>*", ""),
            ("tôi.<i>ij.</i>", "tôi."),
            ("son. <i>ij.</i>", "son."),
            ("ne,<sp>*</sp>", "ne,"),
            ("* Et", "Et"),
            ("<i>Ps.</i> * A", "<i>Ps.</i> A"),
        ] {
            let (text, count) = clean_lyric(lyric, false, ALL).expect(lyric);
            assert_eq!(text, expected, "{lyric}");
            assert!(count > 0);
        }
        // Grafias latinas, comandos TeX e caracteres escapados não são indicações.
        for lyric in [
            "fílij",
            "ijá",
            "Iju",
            "<v>\\textit{a}</v>",
            "$*",
            "†",
            "<sp>V/</sp>",
        ] {
            assert_eq!(clean_lyric(lyric, false, ALL), None, "{lyric}");
        }
        assert_eq!(clean_lyric("ij", true, ALL), None);
    }

    #[test]
    fn an_empty_group_disappears_and_the_bar_stays() {
        let (text, count) = run("%%\n(c4) A(g) *() ve(h) <i>ij.</i>(::) *()men(g)", ALL);
        assert_eq!(count, 3);
        let score = Format::Gabc.parse(&text).unwrap();
        let score = score.scores().next().unwrap();
        let groups: Vec<_> = score
            .groups
            .iter()
            .map(|g| (g.lyric.as_deref().unwrap_or(""), g.notation()))
            .collect();
        let expected = [
            ("", "c4"),
            ("A", "g"),
            ("ve", "h"),
            ("", "::"),
            ("men", "g"),
        ];
        assert_eq!(groups, expected.map(|(a, b)| (a, b.to_string())));
        assert_ne!(score.groups[4].before, Boundary::Continue);
    }
}
