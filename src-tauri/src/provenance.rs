//! A origem gravada nos arquivos exportados: título, autor, versão e, se a pessoa quiser, o GABC.
//! O GABC fica legível sem o Notker: anexo no PDF, bloco `iTXt` no PNG e `<metadata>` no SVG.
use std::path::Path;

pub const EXTENSIONS: &[&str] = &["pdf", "png", "svg"];
const SOFTWARE: &str = concat!("Notker ", env!("CARGO_PKG_VERSION"));

#[derive(Default)]
pub struct Origin {
    pub title: String,
    pub author: String,
    /// Nome e conteúdo de cada GABC, na ordem das peças. Os nomes precisam estar em ordem alfabética.
    pub sources: Vec<(String, String)>,
}

pub fn embed(extension: &str, bytes: Vec<u8>, origin: &Origin) -> Result<Vec<u8>, String> {
    match extension {
        "pdf" => pdf(bytes, origin),
        "png" => png(bytes, origin),
        "svg" => svg(bytes, origin),
        _ => None,
    }
    .ok_or_else(|| "Não foi possível gravar os metadados na exportação.".into())
}

/// Os GABCs de um arquivo exportado. `None` se a extensão não for de exportação.
pub fn extract(path: &Path, bytes: &[u8]) -> Option<Result<Vec<String>, String>> {
    let extension = path.extension()?.to_str()?.to_ascii_lowercase();
    let sources = match extension.as_str() {
        "pdf" => pdf_sources(bytes),
        "png" => png_sources(bytes),
        "svg" => svg_sources(bytes),
        _ => return None,
    };
    Some(if sources.is_empty() {
        Err("Este arquivo não traz o GABC de origem.".into())
    } else {
        Ok(sources)
    })
}

fn find(bytes: &[u8], pattern: &[u8]) -> Option<usize> {
    bytes.windows(pattern.len()).position(|w| w == pattern)
}

// PDF: uma atualização incremental acrescenta objetos ao fim, sem tocar no que já foi escrito.

const PDF_SOURCE: &[u8] = b"<< /Type /EmbeddedFile /Subtype /text#2Fx-gabc /Length ";

/// O dicionário da última definição do objeto, sem o `>>` final. Serve para o
/// catálogo sem compressão de `ui/pdf.ts` e do Cairo (impressão da WebView).
fn pdf_dictionary(bytes: &[u8], id: usize) -> Option<&[u8]> {
    let header = format!("\n{id} 0 obj\n");
    let start = bytes.windows(header.len()).rposition(|w| w == header.as_bytes())? + header.len();
    let body = &bytes[start..start + find(&bytes[start..], b"endobj")?];
    body.trim_ascii().strip_suffix(b">>").filter(|body| body.starts_with(b"<<"))
}

/// Texto em UTF-16, a forma que todo leitor de PDF entende.
fn pdf_text(text: &str) -> String {
    let hex: String = text.encode_utf16().map(|unit| format!("{unit:04X}")).collect();
    format!("<FEFF{hex}>")
}

fn pdf(mut bytes: Vec<u8>, origin: &Origin) -> Option<Vec<u8>> {
    let tail = bytes.len().saturating_sub(200);
    let end = String::from_utf8_lossy(&bytes[tail..]).into_owned();
    let number = |key: &str| -> Option<usize> {
        end.rsplit_once(key)?.1.split_whitespace().next()?.parse().ok()
    };
    let (first, previous) = (number("/Size ")?, number("startxref")?);
    // Só o catálogo é reescrito. Anexos ou cifra que já existam são recusados,
    // em vez de sobrescritos.
    let root = number("/Root ")?;
    let mut catalog = pdf_dictionary(&bytes, root)?.to_vec();
    let has = |key: &[u8]| find(&catalog, key).is_some();
    if !has(b"/Catalog") || has(b"/Names") || has(b"/AF ") || end.contains("/Encrypt") {
        return None;
    }

    let mut info = format!("<< /Creator {0} /Producer {0}", pdf_text(SOFTWARE));
    for (key, value) in [("Title", &origin.title), ("Author", &origin.author)] {
        if !value.is_empty() {
            info += &format!(" /{key} {}", pdf_text(value));
        }
    }
    let mut objects = vec![(info + " >>").into_bytes()];
    let (mut names, mut files) = (String::new(), String::new());
    for (name, text) in &origin.sources {
        let id = first + objects.len();
        let mut stream = PDF_SOURCE.to_vec();
        stream.extend(format!("{} >>\nstream\n{text}\nendstream", text.len()).bytes());
        let name = pdf_text(name);
        objects.push(stream);
        objects.push(
            format!("<< /Type /Filespec /F {name} /UF {name} /AFRelationship /Source /EF << /F {id} 0 R /UF {id} 0 R >> >>")
                .into_bytes(),
        );
        names += &format!("{name} {} 0 R ", id + 1);
        files += &format!("{} 0 R ", id + 1);
    }
    if !names.is_empty() {
        catalog.extend(format!(" /Names << /EmbeddedFiles << /Names [{names}] >> >> /AF [{files}]").bytes());
    }
    catalog.extend(b" >>");

    let count = objects.len();
    let mut offsets = Vec::new();
    let numbered = objects.into_iter().enumerate().map(|(i, body)| (first + i, body));
    for (id, body) in numbered.chain([(root, catalog)]) {
        offsets.push(bytes.len());
        bytes.extend(format!("{id} 0 obj\n").bytes());
        bytes.extend(body);
        bytes.extend(b"\nendobj\n");
    }
    let entry = |offset: &usize| format!("{offset:010} 00000 n \n");
    let start = bytes.len();
    bytes.extend(
        format!(
            "xref\n{root} 1\n{}{first} {count}\n{}trailer\n<< /Size {} /Root {root} 0 R /Info {first} 0 R /Prev {previous} >>\nstartxref\n{start}\n%%EOF\n",
            entry(&offsets[count]),
            offsets[..count].iter().map(entry).collect::<String>(),
            first + count,
        )
        .bytes(),
    );
    Some(bytes)
}

fn pdf_sources(mut bytes: &[u8]) -> Vec<String> {
    let mut sources = Vec::new();
    while let Some(at) = find(bytes, PDF_SOURCE) {
        bytes = &bytes[at + PDF_SOURCE.len()..];
        let digits = bytes.iter().take_while(|b| b.is_ascii_digit()).count();
        let length = str::from_utf8(&bytes[..digits]).ok().and_then(|n| n.parse::<usize>().ok());
        let text = bytes[digits..]
            .strip_prefix(b" >>\nstream\n")
            .and_then(|data| data.get(..length?))
            .and_then(|data| String::from_utf8(data.to_vec()).ok());
        if let Some(text) = text {
            bytes = &bytes[digits + text.len()..];
            sources.push(text);
        }
    }
    sources
}

// PNG: blocos de texto logo depois do cabeçalho IHDR.

const PNG_SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";
/// Assinatura e IHDR, que tem sempre 13 bytes de dados.
const PNG_HEADER: usize = 8 + 25;

fn png(bytes: Vec<u8>, origin: &Origin) -> Option<Vec<u8>> {
    if !bytes.starts_with(PNG_SIGNATURE) || bytes.len() < PNG_HEADER {
        return None;
    }
    let mut out = bytes[..PNG_HEADER].to_vec();
    let fields = [("Title", &*origin.title), ("Author", &*origin.author), ("Software", SOFTWARE)];
    let sources = origin.sources.iter().map(|(_, text)| ("gabc", &**text));
    for (key, text) in fields.into_iter().chain(sources) {
        if text.is_empty() {
            continue;
        }
        // Sem compressão, idioma nem palavra-chave traduzida.
        let body = [b"iTXt", key.as_bytes(), &[0; 5], text.as_bytes()].concat();
        let mut crc = flate2::Crc::new();
        crc.update(&body);
        out.extend(u32::try_from(body.len() - 4).ok()?.to_be_bytes());
        out.extend(body);
        out.extend(crc.sum().to_be_bytes());
    }
    out.extend(&bytes[PNG_HEADER..]);
    Some(out)
}

fn png_sources(bytes: &[u8]) -> Vec<String> {
    let mut sources = Vec::new();
    let mut rest = bytes.strip_prefix(PNG_SIGNATURE).unwrap_or_default();
    while let Some((length, after)) = rest.split_first_chunk::<4>() {
        let length = u32::from_be_bytes(*length) as usize;
        let Some(end) = length.checked_add(4) else { break };
        let Some(body) = after.get(..end) else { break };
        if let Some(text) = body.strip_prefix(b"iTXtgabc\0\0\0\0\0")
            && let Ok(text) = String::from_utf8(text.to_vec())
        {
            sources.push(text);
        }
        rest = after.get(end + 4..).unwrap_or_default();
    }
    sources
}

// SVG: Dublin Core, que Inkscape e outros programas leem, e o GABC em um elemento próprio.

const SVG_OPEN: &str = "<notker:gabc>";
const SVG_CLOSE: &str = "</notker:gabc>";

fn xml(text: &str) -> String {
    text.chars()
        // O XML 1.0 não aceita outros caracteres de controle.
        .filter(|&c| c >= ' ' && !matches!(c, '\u{fffe}' | '\u{ffff}') || matches!(c, '\t' | '\n' | '\r'))
        .collect::<String>()
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('\r', "&#13;")
}

fn svg(bytes: Vec<u8>, origin: &Origin) -> Option<Vec<u8>> {
    let text = String::from_utf8(bytes).ok()?;
    let tag = text.find("<svg")?;
    let at = tag + text[tag..].find('>')? + 1;
    let mut data = String::from(
        r#"<metadata xmlns:notker="https://github.com/AISCGre-BR/notker"><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#" xmlns:dc="http://purl.org/dc/elements/1.1/"><rdf:Description rdf:about="">"#,
    );
    for (key, value) in [("title", &origin.title), ("creator", &origin.author)] {
        if !value.is_empty() {
            data += &format!("<dc:{key}>{}</dc:{key}>", xml(value));
        }
    }
    data += &format!("<dc:description>Gerado com {SOFTWARE}</dc:description></rdf:Description></rdf:RDF>");
    for (_, source) in &origin.sources {
        data += &format!("{SVG_OPEN}{}{SVG_CLOSE}", xml(source));
    }
    data += "</metadata>";
    Some(format!("{}{data}{}", &text[..at], &text[at..]).into_bytes())
}

fn svg_sources(bytes: &[u8]) -> Vec<String> {
    let text = String::from_utf8_lossy(bytes);
    text.split(SVG_OPEN)
        .skip(1)
        .filter_map(|part| part.split_once(SVG_CLOSE))
        .map(|(source, _)| {
            source
                .replace("&#13;", "\r")
                .replace("&gt;", ">")
                .replace("&lt;", "<")
                .replace("&amp;", "&")
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const GABC: &str = "name: Glória & <paz>;\r\n%%\r\n(c4) Gló(g|vi)ri(h)a(g) <sp>V/</sp> &lt;(::)\r\n";

    fn origin(count: usize) -> Origin {
        Origin {
            title: "Glória & <paz>".into(),
            author: "João 𝄞".into(),
            sources: (1..=count).map(|i| (format!("{i:02}.gabc"), format!("{GABC}% {i}\n"))).collect(),
        }
    }

    /// O mesmo formato de `PdfWriter`, em `ui/pdf.ts`.
    fn blank_pdf() -> Vec<u8> {
        let mut text = String::from("%PDF-1.7\n");
        let mut table = String::from("0000000000 65535 f \n");
        for (i, body) in [
            "<< /Type /Catalog /Pages 2 0 R >>",
            "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 100 100] /Resources << >> >>",
        ]
        .iter()
        .enumerate()
        {
            table += &format!("{:010} 00000 n \n", text.len());
            text += &format!("{} 0 obj\n{body}\nendobj\n", i + 1);
        }
        let start = text.len();
        text += &format!("xref\n0 4\n{table}trailer\n<< /Size 4 /Root 1 0 R >>\nstartxref\n{start}\n%%EOF\n");
        text.into_bytes()
    }

    fn blank_png() -> Vec<u8> {
        let mut out = PNG_SIGNATURE.to_vec();
        for (kind, data) in [
            (b"IHDR", &[0, 0, 0, 1, 0, 0, 0, 1, 8, 0, 0, 0, 0][..]),
            (b"IDAT", &[0x78, 0x9c, 0x63, 0x60, 0, 0, 0, 2, 0, 1][..]),
            (b"IEND", &[][..]),
        ] {
            let body = [&kind[..], data].concat();
            let mut crc = flate2::Crc::new();
            crc.update(&body);
            out.extend((data.len() as u32).to_be_bytes());
            out.extend(&body);
            out.extend(crc.sum().to_be_bytes());
        }
        out
    }

    fn samples() -> [(&'static str, Vec<u8>); 3] {
        let svg = r#"<svg xmlns="http://www.w3.org/2000/svg" width="1"><path d="M0 0"/></svg>"#;
        [("pdf", blank_pdf()), ("png", blank_png()), ("svg", svg.into())]
    }

    #[test]
    fn the_source_survives_every_format() {
        for (extension, blank) in samples() {
            let path = Path::new("x").with_extension(extension.to_uppercase());
            for count in 1..=3 {
                let origin = origin(count);
                let out = embed(extension, blank.clone(), &origin).unwrap();
                let expected: Vec<_> = origin.sources.into_iter().map(|(_, text)| text).collect();
                assert_eq!(extract(&path, &out).unwrap().unwrap(), expected, "{extension}");
                // Um arquivo cortado não derruba a leitura.
                for end in 0..out.len() {
                    let _ = extract(&path, &out[..end]);
                }
            }
        }
        assert!(extract(Path::new("x.gabc"), b"").is_none());
    }

    /// O que o Cairo escreve na impressão: catálogo em várias linhas, fora do
    /// objeto 1.
    #[test]
    fn printed_pdf_keeps_its_catalog() {
        let pdf = b"%PDF-1.4\n1 0 obj\n<</Producer (cairo)>>\nendobj\n7 0 obj\n<</Type /Catalog\n/Pages 2 0 R\n/ViewerPreferences <</DisplayDocTitle true>>>>\nendobj\nxref\n0 1\n0000000000 65535 f \ntrailer\n<</Size 8\n/Root 7 0 R\n/Info 1 0 R>>\nstartxref\n9\n%%EOF\n";
        let out = embed("pdf", pdf.to_vec(), &origin(2)).unwrap();
        let catalog = pdf_dictionary(&out, 7).unwrap();
        for kept in [&b"/DisplayDocTitle true"[..], b"/EmbeddedFiles", b"/Pages 2 0 R"] {
            assert!(find(catalog, kept).is_some());
        }
        assert_eq!(extract(Path::new("x.pdf"), &out).unwrap().unwrap().len(), 2);
        // Um segundo anexo não sobrescreve o primeiro.
        assert!(embed("pdf", out, &origin(1)).is_err());
    }

    #[test]
    fn conductor_marks_roundtrip_in_editable_exports() {
        use notker::{document::{Format, Revision}, maestro::{self, Draft, Mark, Shape}};
        let text = "name: Ensaio;\n%%\n(c4) A(g) B(h) (::)\n";
        let revision = Revision::parse(Format::Gabc, text).unwrap();
        let mark = Mark::new(Draft {
            note: 1, color: "#2459b7".into(),
            shape: Shape::Text { text: "Respire & atenção!".into(), at: [0, -150] },
        }, revision.document.scores().next().unwrap()).unwrap();
        let marked = maestro::with_marks(text, &[mark.clone()]).unwrap();
        let origin = Origin { sources: vec![("ensaio.gabc".into(), marked.clone())], ..Default::default() };
        for (extension, blank) in samples() {
            let bytes = embed(extension, blank, &origin).unwrap();
            let sources = extract(&Path::new("ensaio").with_extension(extension), &bytes).unwrap().unwrap();
            assert_eq!(sources, vec![marked.clone()]);
            let opened = Revision::parse(Format::Gabc, &sources[0]).unwrap();
            assert_eq!(maestro::marks(opened.document.scores().next().unwrap()).unwrap(), vec![mark.clone()]);
        }
    }

    #[test]
    fn author_and_source_are_only_written_when_given() {
        for (extension, blank) in samples() {
            let out = embed(extension, blank, &Origin::default()).unwrap();
            let text = String::from_utf8_lossy(&out);
            for absent in ["Author", "creator", "gabc", "EmbeddedFile"] {
                assert!(!text.contains(absent), "{extension}: {absent}");
            }
            let version = if extension == "pdf" { pdf_text(SOFTWARE) } else { SOFTWARE.into() };
            assert!(text.contains(&version));
            assert!(extract(&Path::new("x").with_extension(extension), &out).unwrap().is_err());
        }
    }

    /// Para conferir com pdfinfo, pdfdetach e xmllint: `NOTKER_AMOSTRAS=pasta cargo test`.
    /// Uma exportação real na pasta, como `entrada.pdf`, substitui a amostra vazia.
    #[test]
    fn samples_for_external_tools() {
        let Some(folder) = std::env::var_os("NOTKER_AMOSTRAS") else { return };
        for (extension, blank) in samples() {
            let blank = std::fs::read(Path::new(&folder).join(format!("entrada.{extension}"))).unwrap_or(blank);
            let path = Path::new(&folder).join("amostra").with_extension(extension);
            std::fs::write(path, embed(extension, blank, &origin(2)).unwrap()).unwrap();
        }
    }
}
