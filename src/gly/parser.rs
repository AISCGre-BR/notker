use super::{Content, Document, Line, Token};
use crate::gabc::ParseError;

#[derive(Clone, Copy, PartialEq)]
enum Block {
    ScoreHeader,
    Auto,
    Music,
    Lyrics,
    DocumentHeader,
    Markup,
}

pub fn parse(source: &str) -> Result<Document<'_>, ParseError> {
    let mut block = Block::ScoreHeader;
    let mut lines = Vec::new();
    for (index, raw) in source.split_inclusive('\n').enumerate() {
        let number = index + 1;
        let code = raw.split_once('%').map_or(raw, |(code, _)| code);
        let code_len = code.len();
        let code = if index == 0 {
            code.trim_start_matches('\u{feff}')
        } else {
            code
        };
        let body = code.trim();
        let before = code_len - code.trim_start().len();
        let suffix = &raw[before + body.len()..];
        let (content, directive_len) = parse_line(body, number, &mut block)?;
        lines.push(Line {
            number,
            prefix: &raw[..before + directive_len],
            content,
            suffix,
        });
    }
    Ok(Document { lines })
}

// Uma diretiva com conteúdo vale só para a linha. Sozinha, abre um bloco.
fn parse_line<'a>(
    body: &'a str,
    number: usize,
    block: &mut Block,
) -> Result<(Content<'a>, usize), ParseError> {
    let marker = match body {
        "" => return Ok((Content::Empty, 0)),
        "\\score" => Some((Block::ScoreHeader, Content::Score)),
        "\\header" => Some((Block::DocumentHeader, Content::DocumentHeader)),
        "\\music" => Some((Block::Music, Content::MusicBlock)),
        "\\lyrics" => Some((Block::Lyrics, Content::LyricsBlock)),
        _ => None,
    };
    if let Some((next, content)) = marker {
        *block = next;
        return Ok((content, 0));
    }
    if let Some(text) = body.strip_prefix("\\markup") {
        *block = Block::Markup;
        return Ok((Content::Markup(text), "\\markup".len()));
    }
    if *block == Block::Markup {
        return Ok((Content::Markup(body), 0));
    }

    let (command, rest) = body.split_once(char::is_whitespace).unwrap_or((body, ""));
    let explicit = match command {
        "\\music" | "\\m" => Some(Block::Music),
        "\\lyrics" | "\\l" => Some(Block::Lyrics),
        "\\header" | "\\score" => {
            return Err(ParseError {
                column: None,
                line: number,
                message: "diretiva de bloco deve ocupar uma linha própria",
            });
        }
        _ => None,
    };
    if explicit.is_none() && matches!(block, Block::DocumentHeader | Block::ScoreHeader) {
        if let Some(header) = header(body) {
            return Ok((header, 0));
        }
        if *block == Block::DocumentHeader {
            return Err(ParseError {
                column: None,
                line: number,
                message: "campo de documento inválido, esperado 'nome: valor'",
            });
        }
    }
    if *block == Block::ScoreHeader {
        *block = Block::Auto;
    }
    let data = if explicit.is_some() {
        rest.trim_start()
    } else {
        body
    };
    let kind = explicit.unwrap_or(*block);
    let lyrics = kind == Block::Lyrics || (kind == Block::Auto && looks_like_lyrics(data));
    let tokens = tokens(data, number, lyrics)?;
    let content = if lyrics {
        Content::Lyrics(tokens)
    } else {
        Content::Music(tokens)
    };
    Ok((content, body.len() - data.len()))
}

fn header(body: &str) -> Option<Content<'_>> {
    let (name, rest) = body.split_once(':')?;
    if name.is_empty()
        || !name
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
    {
        return None;
    }
    let value = rest.trim_start();
    let separator = &body[name.len()..body.len() - value.len()];
    Some(Content::Header {
        name,
        value,
        separator,
    })
}

// Mesma heurística do leitor GLY. Letras ambíguas podem usar a diretiva `\l`.
fn looks_like_lyrics(data: &str) -> bool {
    let non_music = data
        .bytes()
        .filter(u8::is_ascii_alphabetic)
        .any(|c| !b"abcdefghijklmorsvwxz".contains(&c.to_ascii_lowercase()));
    !data.contains('[') && (data.contains("--") || non_music)
}

fn tokens(mut rest: &str, line: usize, lyrics: bool) -> Result<Vec<Token<'_>>, ParseError> {
    let mut result = Vec::new();
    while !rest.is_empty() {
        let word = rest.trim_start();
        let padding = &rest[..rest.len() - word.len()];
        let parenthesized = !lyrics && word.starts_with('(');
        let text;
        if parenthesized {
            let inner = &word[1..];
            let end = delimiter(inner, |ch| ch == ')').ok_or(ParseError {
                column: None,
                line,
                message: "grupo musical GLY sem ')'",
            })?;
            text = &inner[..end];
            rest = &inner[end + 1..];
        } else {
            let end = word.find(char::is_whitespace).unwrap_or(word.len());
            (text, rest) = word.split_at(end);
            if !lyrics && delimiter(text, |ch| matches!(ch, '(' | ')')).is_some() {
                return Err(ParseError {
                    column: None,
                    line,
                    message: "parêntese fora de um grupo musical GLY",
                });
            }
        }
        result.push(Token {
            text,
            padding,
            parenthesized,
        });
    }
    Ok(result)
}

// Um escape GABC ($) protege o caractere seguinte dentro da música.
fn delimiter(text: &str, matches: impl Fn(char) -> bool) -> Option<usize> {
    let mut chars = text.char_indices();
    while let Some((index, ch)) = chars.next() {
        if ch == '$' {
            chars.next();
        } else if matches(ch) {
            return Some(index);
        }
    }
    None
}
