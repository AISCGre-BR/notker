//! Conversões entre as árvores de sintaxe e a representação musical editável.
mod from_gabc;
mod from_gly;
mod to_gabc;
mod to_gly;

pub use from_gabc::from_gabc;
pub use from_gly::from_gly;
pub(crate) use to_gabc::gabc_header;
pub use to_gabc::{GabcExport, document_to_gabc, to_gabc};
pub use to_gly::{document_to_gly, to_gly};

#[derive(Debug, Default)]
pub struct Export {
    pub text: String,
    pub warnings: Vec<Warning>,
}

#[derive(Debug)]
pub struct Warning {
    pub line: usize,
    pub message: String,
}

impl Export {
    fn warn(&mut self, line: usize, message: impl Into<String>) {
        self.warnings.push(Warning {
            line,
            message: message.into(),
        });
    }
}

fn write_comments(output: &mut String, comments: &[crate::music::Comment]) {
    use std::fmt::Write;
    for comment in comments {
        for line in comment.text.lines() {
            writeln!(output, "% {line}").unwrap();
        }
    }
}
