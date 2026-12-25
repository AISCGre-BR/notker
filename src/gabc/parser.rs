use super::{Comment, Group, Header, InlineComment, ParseError, Score, has_word_break};

pub fn parse(source: &str) -> Result<Score<'_>, ParseError> {
    let mut input = Input {
        source,
        rest: source,
        line: 1,
        comments: Vec::new(),
    };
    let (headers, section_break) = input.headers()?;
    let mut groups = Vec::new();
    loop {
        let spacing = input.skip_spacing(groups.len());
        if input.rest.is_empty() {
            return Ok(Score {
                headers,
                section_break,
                groups,
                comments: input.comments,
                trailing: spacing,
            });
        }
        let start = input.offset();
        let line = input.line;
        let (lyric, comments) = input.lyric(groups.len())?;
        let music_start = input.offset();
        let mut music_comments = Vec::new();
        let fields = input.music(groups.len(), &mut music_comments)?;
        groups.push(Group {
            line,
            start,
            music_start,
            end: input.offset(),
            starts_word: groups.is_empty() || has_word_break(spacing),
            lyric,
            fields,
            spacing,
            comments,
            music_comments,
        });
    }
}

struct Input<'a> {
    source: &'a str,
    rest: &'a str,
    line: usize,
    comments: Vec<Comment<'a>>,
}

impl<'a> Input<'a> {
    fn offset(&self) -> usize {
        self.source.len() - self.rest.len()
    }

    fn error_at(&self, offset: usize, message: &'static str) -> ParseError {
        let prefix = &self.source[..offset];
        let line = prefix.rsplit_once('\n').map_or(prefix, |(_, last)| last);
        ParseError {
            line: prefix.matches('\n').count() + 1,
            column: Some(line.chars().count() + 1),
            message,
        }
    }

    // O início e o restante são sufixos do mesmo texto UTF-8.
    fn consumed_since(&self, start: &'a str) -> &'a str {
        &start[..start.len() - self.rest.len()]
    }

    fn take_line(&mut self) -> &'a str {
        let start = self.rest;
        self.rest = start.split_once('\n').map_or("", |(_, rest)| rest);
        self.line += 1;
        self.consumed_since(start)
    }

    fn comment(&mut self, line: usize, text: &'a str, group: Option<usize>) {
        let text = text.trim();
        if !text.is_empty() {
            self.comments.push(Comment { line, group, text });
        }
    }

    fn headers(&mut self) -> Result<(Vec<Header<'a>>, &'a str), ParseError> {
        let mut headers = Vec::new();
        let mut start = self.rest;
        self.rest = self.rest.trim_start_matches('\u{feff}');
        while let Some(first) = self.rest.lines().next() {
            if is_separator(first.trim()) {
                self.take_line();
                return Ok((headers, self.consumed_since(start)));
            }
            if first.trim().is_empty() || first.trim_start().starts_with(['%', '#']) {
                if !first.trim().is_empty() {
                    self.comment(self.line, &first.trim_start()[1..], None);
                }
                self.take_line();
                continue;
            }

            self.rest = self.rest.trim_start();
            let leading = self.consumed_since(start);
            headers.push(self.header(first.trim_start(), leading)?);
            start = self.rest;
        }
        Err(self.error_at(
            self.source.len(),
            "faltou a linha %% que separa o cabeçalho da música",
        ))
    }

    fn header(&mut self, first: &'a str, leading: &'a str) -> Result<Header<'a>, ParseError> {
        let line = self.line;
        let offset = self.offset();
        let (key, part) = first.split_once(':').ok_or_else(|| {
            self.error_at(offset, "esperado um campo 'nome: valor;' ou o separador %%")
        })?;
        let name = key.trim_end();
        if !name
            .split('-')
            .all(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'))
        {
            return Err(self.error_at(offset, "nome de campo inválido"));
        }

        let value_start = first.len() - part.trim_start_matches([' ', '\t']).len();
        let separator = &first[name.len()..value_start];
        self.rest = &self.rest[value_start..];
        let start = self.rest;
        while !self.rest.is_empty() {
            let part = self.take_line();
            if is_separator(part.trim()) {
                break;
            }
            if let Some(ending) = header_ending(part) {
                if let Some((_, text)) = ending.split_once('%') {
                    self.comment(self.line - 1, text, None);
                }
                let raw = self.consumed_since(start);
                let value = &raw[..raw.len() - ending.len()];
                return Ok(Header {
                    line,
                    name,
                    value: value.into(),
                    leading,
                    separator,
                    ending,
                });
            }
        }
        Err(self.error_at(offset + first.trim_end().len(), "campo sem terminador ';'"))
    }

    fn next(&mut self) -> Option<char> {
        let ch = self.rest.chars().next()?;
        self.rest = &self.rest[ch.len_utf8()..];
        self.line += usize::from(ch == '\n');
        Some(ch)
    }

    // O comentário suprime a quebra de linha. Espaços antes dele continuam
    // delimitando palavras, por exemplo "A(g)%...\nmen(h)" e "A(g) %...\nmen(h)".
    fn skip_spacing(&mut self, next_group: usize) -> &'a str {
        let start = self.rest;
        let mut inline = next_group > 0;
        while let Some(ch) = self.rest.chars().next() {
            if ch == '%' {
                // No fim da linha, o comentário pertence ao grupo anterior.
                let group = if inline { next_group - 1 } else { next_group };
                self.comment(
                    self.line,
                    &self.rest.lines().next().unwrap()[1..],
                    Some(group),
                );
                self.take_line();
            } else if ch.is_ascii_whitespace() {
                if ch == '\n' {
                    inline = false;
                }
                self.next();
            } else {
                break;
            }
        }
        self.consumed_since(start)
    }

    fn lyric(&mut self, group: usize) -> Result<(String, Vec<InlineComment<'a>>), ParseError> {
        let mut comments = Vec::new();
        let start = self.offset();
        let mut text = String::new();
        let mut translation = None;
        while !self.rest.is_empty() {
            let before = self.rest;
            let ch = self.next().unwrap();
            match ch {
                '(' if translation.is_none() => return Ok((text, comments)),
                ')' if translation.is_none() => {
                    return Err(self.error_at(self.offset() - 1, "')' sem abertura"));
                }
                '%' => {
                    self.comment(self.line, &before.lines().next().unwrap()[1..], Some(group));
                    self.take_line();
                    let comment = self.consumed_since(before);
                    comments.push(InlineComment {
                        byte_offset: text.len(),
                        text: comment,
                    });
                }
                '$' => {
                    text.push(ch);
                    text.push(self.next().ok_or_else(|| {
                        self.error_at(self.offset() - 1, "escape '$' incompleto")
                    })?);
                }
                '<' => {
                    text.push('<');
                    let Some((_, close)) = [("v>", "</v>"), ("sp>", "</sp>"), ("alt>", "</alt>")]
                        .into_iter()
                        .find(|(open, _)| self.rest.starts_with(open))
                    else {
                        continue;
                    };
                    let Some((literal, after)) = self.rest.split_once(close) else {
                        return Err(
                            self.error_at(self.offset() - 1, "marcação literal sem fechamento")
                        );
                    };
                    text.push_str(literal);
                    text.push_str(close);
                    self.line += literal.matches('\n').count();
                    self.rest = after;
                }
                _ => {
                    if ch == '[' {
                        translation = Some(self.offset() - 1);
                    }
                    if ch == ']' {
                        translation = None;
                    }
                    text.push(ch);
                }
            }
        }
        Err(match translation {
            Some(offset) => self.error_at(offset, "tradução sem ']'"),
            None => self.error_at(start, "texto sem grupo musical '(...)'"),
        })
    }

    fn music(
        &mut self,
        group: usize,
        comments: &mut Vec<InlineComment<'a>>,
    ) -> Result<Vec<&'a str>, ParseError> {
        let line = self.line;
        let mut fields = Vec::new();
        let mut start = 0;
        let mut directive = None;
        let mut chars = self.rest.char_indices();
        while let Some((index, ch)) = chars.next() {
            match ch {
                '$' => {
                    chars.next();
                }
                '%' if directive.is_none() => {
                    let end = chars
                        .by_ref()
                        .find(|&(_, c)| c == '\n')
                        .map_or(self.rest.len(), |(i, _)| i + 1);
                    let raw = &self.rest[index..end];
                    let number = line + self.rest[..index].matches('\n').count();
                    self.comment(number, &raw[1..], Some(group));
                    comments.push(InlineComment {
                        byte_offset: index,
                        text: raw,
                    });
                }
                '[' => directive = Some(index),
                ']' => directive = None,
                '(' if directive.is_none() => {
                    return Err(self.error_at(
                        self.offset() + index,
                        "'(' inesperado dentro do grupo musical",
                    ));
                }
                '|' | ')' => {
                    if ch == ')'
                        && let Some(open) = directive
                    {
                        return Err(self.error_at(self.offset() + open, "diretiva musical sem ']'"));
                    }
                    fields.push(&self.rest[start..index]);
                    if ch == ')' {
                        self.line += self.rest[..index].matches('\n').count();
                        self.rest = &self.rest[index + 1..];
                        return Ok(fields);
                    }
                    start = index + 1;
                }
                _ => {}
            }
        }
        if let Some(open) = directive {
            return Err(self.error_at(self.offset() + open, "diretiva musical sem ']'"));
        }
        Err(self.error_at(self.offset() - 1, "grupo musical sem ')'"))
    }
}

// O terminador pode ser ';' ou ';;', seguido de espaços e comentário.
// Um ponto e vírgula no meio de uma referência bibliográfica faz parte do valor.
fn header_ending(part: &str) -> Option<&str> {
    for (index, _) in part.match_indices(';') {
        let after = part[index + 1..].trim_start();
        if after.is_empty() || after.starts_with('%') {
            let value = &part[..index];
            let value = value
                .strip_suffix(';')
                .unwrap_or(value)
                .trim_end_matches([' ', '\t']);
            return Some(&part[value.len()..]);
        }
    }
    None
}

fn is_separator(line: &str) -> bool {
    line.starts_with("%%") && line.trim_matches('%').is_empty()
}
