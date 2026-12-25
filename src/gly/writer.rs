use super::{Content, Document};

/// Recompõe cada linha a partir dos campos e grupos reconhecidos pelo parser.
pub fn write(document: &Document<'_>) -> String {
    let mut output = String::new();
    for line in &document.lines {
        output.push_str(line.prefix);
        match &line.content {
            Content::Empty => {}
            Content::Score => output.push_str("\\score"),
            Content::DocumentHeader => output.push_str("\\header"),
            Content::MusicBlock => output.push_str("\\music"),
            Content::LyricsBlock => output.push_str("\\lyrics"),
            Content::Markup(text) => output.push_str(text),
            Content::Header {
                name,
                separator,
                value,
            } => {
                output.push_str(name);
                output.push_str(separator);
                output.push_str(value);
            }
            Content::Music(tokens) | Content::Lyrics(tokens) => {
                let music = matches!(line.content, Content::Music(_));
                for token in tokens {
                    let wrap = token.parenthesized
                        || (music
                            && (token.text.is_empty() || token.text.contains(char::is_whitespace)));
                    output.push_str(token.padding);
                    if wrap {
                        output.push('(');
                    }
                    output.push_str(token.text);
                    if wrap {
                        output.push(')');
                    }
                }
            }
        }
        output.push_str(line.suffix);
    }
    output
}
