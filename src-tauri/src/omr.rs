//! Leitura de uma página por vez. O editor só muda depois de validar o rascunho inteiro.
use crate::editor::{SharedEditor, View};
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader};
use notker::document::{Format, Revision};
use serde::Serialize;
use std::{io::Cursor, sync::Mutex};
use tauri::ipc::{InvokeBody, Request, Response};

/// Envia o original em binário, sem permitir que a interface leia caminhos arbitrários.
#[derive(Default)]
pub struct Reference(Mutex<Option<Vec<u8>>>);

impl Reference {
    pub fn store(&self, bytes: Vec<u8>) {
        *self.0.lock().unwrap() = Some(bytes);
    }
}

#[tauri::command]
pub fn take_reference(reference: tauri::State<'_, Reference>) -> Result<Response, String> {
    reference
        .0
        .lock()
        .unwrap()
        .take()
        .map(Response::new)
        .ok_or_else(|| "Nenhuma referência pendente.".into())
}

#[derive(Serialize)]
pub struct Reading {
    gabc: String,
    overlay: String,
    warnings: Vec<String>,
}

/// TIFF e PNM de scanners precisam de uma cópia em PNG para a referência e o leitor.
pub fn scan_png(bytes: &[u8]) -> Result<Vec<u8>, String> {
    let mut decoder = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| e.to_string())?
        .into_decoder()
        .map_err(|e| e.to_string())?;
    let (w, h) = decoder.dimensions();
    if w > 16384 || h > 16384 || u64::from(w) * u64::from(h) > 40_000_000 {
        return Err("Use até 40 megapixels e 16384 px por lado.".into());
    }
    let orientation = decoder.orientation().map_err(|e| e.to_string())?;
    let mut image = DynamicImage::from_decoder(decoder).map_err(|e| e.to_string())?;
    image.apply_orientation(orientation);
    let mut out = Cursor::new(Vec::new());
    image
        .write_to(&mut out, ImageFormat::Png)
        .map_err(|e| e.to_string())?;
    Ok(out.into_inner())
}

fn recognize(bytes: &[u8]) -> Result<Reading, String> {
    let image = notker_omr::Image::from_bytes(bytes)?;
    let result = notker_omr::recognize(&image)?;
    Ok(Reading {
        overlay: result.prediction_svg(&image),
        gabc: result.gabc,
        warnings: result.warnings,
    })
}

#[tauri::command]
pub async fn recognize_page(request: Request<'_>) -> Result<Reading, String> {
    let InvokeBody::Raw(bytes) = request.body() else {
        return Err("Envie a página como imagem.".into());
    };
    let bytes = bytes.clone();
    tauri::async_runtime::spawn_blocking(move || recognize(&bytes))
        .await
        .map_err(|_| "Não foi possível reconhecer esta página.".to_owned())?
}

fn transcription(pages: &[String]) -> Result<Revision, String> {
    let mut source = String::from("%%\n");
    for page in pages {
        // O leitor padrão gera apenas a notação quadrada, com uma clave em cada página.
        let body = page
            .strip_prefix("%%\n")
            .ok_or("Página sem cabeçalho GABC.")?;
        source.push_str(body.trim_end());
        source.push('\n');
    }
    Revision::parse(Format::Gabc, &source)
}

#[tauri::command]
pub fn open_transcription(
    editor: tauri::State<'_, SharedEditor>,
    pages: Vec<String>,
) -> Result<View, String> {
    let document = transcription(&pages)?;
    Ok(editor.lock().unwrap().load_draft(document))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_scanner_images_for_the_viewer() {
        let png = scan_png(b"P5\n2 1\n255\n\x00\xff").unwrap();
        let decoded = image::load_from_memory_with_format(&png, ImageFormat::Png).unwrap();
        assert_eq!(decoded.to_luma8().as_raw(), &[0, 255]);
        assert!(scan_png(b"lixo").is_err());
    }

    #[test]
    fn reads_a_real_score_and_combines_pages_in_order() {
        let image = include_bytes!("../../tests/visual/expected/620-notker.png");
        let reading = recognize(image).unwrap();
        assert!(reading.overlay.contains(r##"fill="#ef001c""##));
        assert!(reading.overlay.contains("<path "));
        assert!(!reading.overlay.contains("<image "));
        let doc = transcription(&[reading.gabc, "%%\n(f3) Lux(h) (::)".into()]).unwrap();
        let source = doc.gabc_source(0).unwrap();
        assert_eq!(source.matches("%%").count(), 1);
        assert!(source.find("I(e)").unwrap() < source.find("Lux(").unwrap());
        assert!(recognize(b"sem imagem").is_err());
    }
}
