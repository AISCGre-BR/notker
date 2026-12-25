use super::{Group, Score, has_word_break};

/// Reconstrói o GABC a partir da partitura, preservando comentários e espaços.
pub fn write(score: &Score<'_>) -> String {
    let mut output = String::new();
    for header in &score.headers {
        output.push_str(header.leading);
        output.push_str(header.name);
        output.push_str(header.separator);
        output.push_str(&header.value);
        output.push_str(header.ending);
    }
    output.push_str(score.section_break);

    for (index, group) in score.groups.iter().enumerate() {
        write_spacing(&mut output, group, index == 0);
        write_lyric(&mut output, group);
        output.push('(');
        output.push_str(&group.fields.join("|"));
        output.push(')');
    }
    output.push_str(score.trailing);
    output
}

fn write_spacing(output: &mut String, group: &Group<'_>, first: bool) {
    if first || group.starts_word == has_word_break(group.spacing) {
        output.push_str(group.spacing);
    } else if group.starts_word {
        output.push(' ');
        output.push_str(group.spacing);
    } else {
        // Ao unir palavras, só a quebra de linha do comentário pode ficar.
        for line in group.spacing.split_inclusive('\n') {
            if let Some(comment) = line.find('%') {
                output.push_str(&line[comment..]);
            }
        }
    }
}

fn write_lyric(output: &mut String, group: &Group<'_>) {
    let mut start = 0;
    for comment in &group.comments {
        // Se a letra mudou, o comentário precisa continuar entre caracteres UTF-8.
        let end = group.lyric.floor_char_boundary(comment.byte_offset);
        output.push_str(&group.lyric[start..end]);
        output.push_str(comment.text);
        start = end;
    }
    output.push_str(&group.lyric[start..]);
}
