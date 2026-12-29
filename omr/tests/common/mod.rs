use notker::document::Format;
pub fn pitches(source: &str) -> Vec<char> {
    let doc = Format::Gabc.parse(source).unwrap();
    doc.scores()
        .flat_map(|s| s.notes())
        .map(|n| n.position.letter())
        .collect()
}

pub fn errors(a: &[char], b: &[char]) -> usize {
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.iter().enumerate() {
        let mut prev = i;
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let old = row[j + 1];
            row[j + 1] = (old + 1).min(row[j] + 1).min(prev + usize::from(x != y));
            prev = old;
        }
    }
    row[b.len()]
}

pub const CASES: &[&str] = &["132", "1976", "339", "556", "620", "650", "9492"];
