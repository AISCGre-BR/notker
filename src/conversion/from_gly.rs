use crate::gly::{self, Content, Token, is_clef, is_control};
use crate::music::{self, Boundary, Comment, Document, Group, Header, Item, Score, Syllable};

use std::collections::BTreeMap;
use std::ops::RangeInclusive;

/// O vínculo entre letra e música só pode ser resolvido ao fim de cada peça.
/// A ordem das linhas de música em relação às de letra é livre no GLY.
#[derive(Default)]
struct Piece<'a> {
    headers: Vec<Header>,
    comments: Vec<Comment>,
    body_comments: Vec<Comment>,
    music: Vec<(usize, &'a str)>,
    lyrics: Vec<Syllable>,
}

pub fn from_gly(source: &gly::Document<'_>) -> Document {
    let mut document = Document::default();
    let mut piece = Piece::default();
    let mut global = false;
    for line in &source.lines {
        let number = line.number;
        match &line.content {
            Content::Score | Content::DocumentHeader | Content::Markup(_) => {
                std::mem::take(&mut piece).finish(&mut document);
                global = matches!(line.content, Content::DocumentHeader);
                if let Content::Markup(text) = line.content {
                    document.items.push(Item::Markup {
                        line: number,
                        text: text.into(),
                    });
                }
            }
            Content::Header { name, value, .. } => {
                let header = Header {
                    line: number,
                    name: (*name).into(),
                    value: (*value).into(),
                };
                if global {
                    document.items.push(Item::Header(header));
                } else {
                    piece.headers.push(header);
                }
            }
            Content::Music(groups) => piece
                .music
                .extend(groups.iter().map(|group| (number, group.text))),
            Content::Lyrics(tokens) => piece.add_lyrics(number, tokens),
            _ => {}
        }
        if let Some(text) = line.comment() {
            let comment = Comment {
                line: number,
                text: text.into(),
            };
            match line.content {
                Content::Music(_)
                | Content::Lyrics(_)
                | Content::MusicBlock
                | Content::LyricsBlock => {
                    piece.body_comments.push(comment);
                }
                Content::Empty if !piece.music.is_empty() || !piece.lyrics.is_empty() => {
                    piece.body_comments.push(comment);
                }
                Content::Markup(_) | Content::DocumentHeader => document.comments.push(comment),
                _ if global => document.comments.push(comment),
                _ => piece.comments.push(comment),
            }
        }
    }
    piece.finish(&mut document);
    document
}

impl Piece<'_> {
    fn add_lyrics(&mut self, line: usize, tokens: &[Token<'_>]) {
        let last = tokens.iter().rposition(|token| token.text != "--");
        for (index, token) in tokens.iter().enumerate() {
            if token.text == "--" {
                continue;
            }
            let after = if Some(index) == last {
                Boundary::Line
            } else if tokens[index + 1].text == "--" {
                Boundary::Continue
            } else {
                Boundary::Word
            };
            self.lyrics.push(Syllable {
                line,
                text: token.text.into(),
                after,
            });
        }
    }

    fn finish(self, document: &mut Document) {
        if self.headers.is_empty() && self.music.is_empty() && self.lyrics.is_empty() {
            document.comments.extend(self.comments);
            document.comments.extend(self.body_comments);
            return;
        }
        let mut score = Score {
            comments: self.comments,
            headers: self.headers,
            ..Score::default()
        };
        let nabc_lines = score.nabc_lines();
        let staff_lines = score.staff_lines();
        let mut lyrics = self.lyrics.into_iter().peekable();
        let mut boundary = Boundary::Word;
        let mut anchors = BTreeMap::new();
        for (index, (line, notes)) in self.music.into_iter().enumerate() {
            let syllable = lyrics.next_if(|syl| accepts(notes, &syl.text));
            if !self.body_comments.is_empty() {
                // Cada linha pode conter vários grupos. Na letra, o índice do
                // grupo só é conhecido depois de saltar as claves e divisões.
                let mut register = |line: usize| {
                    let range = anchors.entry(line).or_insert(index..=index);
                    *range = *range.start()..=index;
                };
                register(line);
                if let Some(syllable) = &syllable {
                    register(syllable.line);
                }
            }
            // Uma divisão não consome a quebra reservada à próxima sílaba.
            let before = if boundary == Boundary::Line && syllable.is_none() {
                Boundary::Word
            } else {
                boundary
            };
            let lyric = syllable.map(|syl| {
                boundary = syl.after;
                syl.text
                    .strip_prefix('!')
                    .unwrap_or(&syl.text)
                    .replace('_', " ")
            });
            score.groups.push(Group {
                comments: Vec::new(),
                line,
                lyric,
                before,
                segments: music::parse_staff_segments(notes, nabc_lines, staff_lines),
            });
        }
        attach_comments(&mut score, self.body_comments, &anchors);
        score.pending_lyrics = lyrics.collect();
        document.items.push(Item::Score(score));
    }
}

fn attach_comments(
    score: &mut Score,
    comments: Vec<Comment>,
    groups_by_line: &BTreeMap<usize, RangeInclusive<usize>>,
) {
    if score.groups.is_empty() {
        score.comments.extend(comments);
        return;
    }
    let mut previous = None;
    for comment in comments {
        // Uma anotação na mesma linha pertence ao último grupo. Linhas
        // consecutivas de comentário continuam a anotação no mesmo ponto.
        let index = if let Some(groups) = groups_by_line.get(&comment.line) {
            *groups.end()
        } else if let Some((line, index)) = previous
            && line + 1 == comment.line
        {
            index
        } else if let Some((_, groups)) = groups_by_line.range(comment.line..).next() {
            *groups.start()
        } else {
            score.groups.len() - 1
        };
        previous = Some((comment.line, index));
        score.groups[index].comments.push(comment);
    }
}

fn accepts(notes: &str, lyric: &str) -> bool {
    !is_clef(notes) && (!is_control(notes) || lyric.starts_with('!') || lyric == "*")
}
