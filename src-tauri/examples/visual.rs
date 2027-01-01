#[path = "../src/source.rs"]
mod source;

fn main() {
    let mut paths = std::env::args().skip(1).peekable();
    let with_positions = paths.next_if(|arg| arg == "--positions").is_some();
    let with_booklet_basis = paths.next_if(|arg| arg == "--booklet-basis").is_some();
    for path in paths {
        let source = std::fs::read_to_string(path).unwrap();
        let doc = notker::document::Format::Gabc.parse(&source).unwrap();
        let page = &notker_render::Page::for_document(&doc)[0];
        let json = if with_positions {
            serde_json::to_string(&(page, source::positions(&source).unwrap()))
        } else if with_booklet_basis {
            let score = doc.scores().next().unwrap();
            serde_json::to_string(&(page, notker::document::booklet_basis(score)))
        } else {
            serde_json::to_string(page)
        };
        println!("{}", json.unwrap());
    }
}
