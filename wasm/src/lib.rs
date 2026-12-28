//! Interface mínima para WebAssembly, sem wasm-bindgen.
//! O arquivo `notker-render.js` cuida da memória e das conversões.
use notker::document::{Format, Revision};
use notker_render::{
    Modern, Options, Page, TEXT_FONTS, render_modern, render_page, required_fonts,
};

/// Reserva memória para o JavaScript escrever um argumento.
#[unsafe(no_mangle)]
pub extern "C" fn notker_alloc(length: usize) -> *mut u8 {
    Box::into_raw(vec![0u8; length].into_boxed_slice()).cast()
}

/// # Safety
/// `pointer` e `length` precisam vir de `notker_alloc` ou de `notker_render`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn notker_free(pointer: *mut u8, length: usize) {
    // SAFETY: garantido por quem chama.
    drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(pointer, length)) });
}

/// Desenha a partitura. O resultado começa com o tamanho total (u32, little
/// endian) e um byte que vale 1 em caso de erro, seguidos do texto UTF-8.
///
/// # Safety
/// Os dois pares precisam indicar memória reservada com `notker_alloc`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn notker_render(
    source: *const u8,
    source_length: usize,
    options: *const u8,
    options_length: usize,
) -> *mut u8 {
    // SAFETY: garantido por quem chama.
    let (source, options) = unsafe {
        (
            std::slice::from_raw_parts(source, source_length),
            std::slice::from_raw_parts(options, options_length),
        )
    };
    let (failed, text) = match run(source, options) {
        Ok(text) => (0, text),
        Err(error) => (1, error),
    };
    let length = text.len() + 5;
    let mut result = Vec::with_capacity(length);
    result.extend((length as u32).to_le_bytes());
    result.push(failed);
    result.extend(text.as_bytes());
    Box::into_raw(result.into_boxed_slice()).cast()
}

/// As opções vêm uma por linha, como `nome=valor`.
fn run(source: &[u8], settings: &[u8]) -> Result<String, String> {
    let utf8 = |bytes| std::str::from_utf8(bytes).map_err(|e| e.to_string());
    let mut options = Options::default();
    let mut format = Format::Gabc;
    let mut piece = 1usize;
    let mut fonts = false;
    let mut modern: Option<Modern> = None;
    for line in utf8(settings)?.lines() {
        let (key, value) = line.split_once('=').ok_or("opção sem valor")?;
        match (key, value) {
            ("format", "gabc") => format = Format::Gabc,
            ("format", "gly") => format = Format::Gly,
            ("format", _) => return Err("format: use gabc ou gly".into()),
            ("piece", n) => piece = n.parse().map_err(|_| "piece: use um número")?,
            ("background", on) => options.background = on == "true",
            ("listFonts", on) => fonts = on == "true",
            _ if Modern::KEYS.contains(&key) => {
                modern.get_or_insert_default().set(key, value)?;
            }
            _ => options.engraving.set(key, value)?,
        }
    }
    let revision = Revision::parse(format, utf8(source)?).map_err(|e| e.to_string())?;
    let pages = Page::for_document(&revision.document);
    let page = piece
        .checked_sub(1)
        .and_then(|i| pages.get(i))
        .ok_or_else(|| format!("a peça {piece} não existe"))?;
    if fonts {
        let mut list = required_fonts(page, &options.engraving);
        if modern.is_some() {
            list.retain(|f| TEXT_FONTS.contains(&f.family) || f.family == "Junicode");
        }
        let lines: Vec<_> = list
            .iter()
            .map(|f| format!("{}\t{}", f.family, f.file))
            .collect();
        return Ok(lines.join("\n"));
    }
    Ok(match modern {
        Some(modern) => render_modern(page, &options, &modern, false).concat(),
        None => render_page(page, &options),
    })
}
