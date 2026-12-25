//! Execute com `cargo run --example edit`.
use notker::document::{Format, Revision};
use notker::music::StaffPosition;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let source = "name: Kyrie;\n%%\n(c4) Ky(gh)ri(g)e(f.) (::)\n";
    let mut revision = Revision::parse(Format::Gabc, source)?;
    let score = revision
        .document
        .scores_mut()
        .next()
        .ok_or("peça ausente")?;
    let second = score.notes_mut().nth(1).ok_or("segunda nota ausente")?;
    second.position = StaffPosition::from_letter('f').ok_or("posição inválida")?;

    for format in [Format::Gabc, Format::Gly] {
        let output = revision.write(format)?;
        for text in output.files {
            print!("{text}");
        }
    }
    Ok(())
}
