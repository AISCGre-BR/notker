use image::{DynamicImage, ImageDecoder, codecs::jpeg::JpegDecoder, metadata::Orientation};
use std::io::Cursor;

/// Imagem em tons de cinza, em ordem de leitura. Zero é preto, 255 é branco.
pub struct Image {
    pub(crate) width: usize,
    pub(crate) height: usize,
    pub(crate) gray: Vec<u8>,
    /// O arquivo de origem, para mostrar a página como ela é.
    pub(crate) source: Option<Source>,
}

pub(crate) struct Source {
    pub mime: &'static str,
    pub bytes: Vec<u8>,
}

pub(crate) fn encode_png(
    width: usize,
    height: usize,
    color: png::ColorType,
    data: &[u8],
) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    let mut enc = png::Encoder::new(&mut bytes, width as u32, height as u32);
    enc.set_color(color);
    enc.set_depth(png::BitDepth::Eight);
    let mut writer = enc.write_header().map_err(|e| e.to_string())?;
    writer.write_image_data(data).map_err(|e| e.to_string())?;
    writer.finish().map_err(|e| e.to_string())?;
    Ok(bytes)
}

// A média RGB apaga hastes finas de São Galo em vermelho. A oposição
// vermelho/verde recupera o contraste sem modificar o fundo do SVG.
fn paper_value([r, g, b]: [u8; 3]) -> u32 {
    let red = r.saturating_sub(g.max(b));
    if red > 16 {
        return u32::from(g.max(b).saturating_sub(red / 4));
    }
    (u32::from(r) * 30 + u32::from(g) * 59 + u32::from(b) * 11) / 100
}

fn check_size(w: usize, h: usize) -> Result<(), String> {
    if w == 0 || h == 0 || w > 16384 || h > 16384 || w * h > 40_000_000 {
        return Err("Dimensões inválidas. Use até 40 megapixels e 16384 px por lado.".into());
    }
    Ok(())
}

impl Image {
    pub fn new(width: usize, height: usize, gray: Vec<u8>) -> Result<Self, String> {
        check_size(width, height)?;
        if gray.len() != width * height {
            return Err("Quantidade incorreta de pixels.".into());
        }
        Ok(Self {
            width,
            height,
            gray,
            source: None,
        })
    }

    /// Lê PNG ou JPEG, conforme o conteúdo e não a extensão.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, String> {
        if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
            Self::from_jpeg(bytes)
        } else if bytes.starts_with(b"\x89PNG") {
            Self::from_png(bytes)
        } else {
            Err("Formato não reconhecido. Use uma imagem PNG ou JPEG.".into())
        }
    }

    pub fn from_jpeg(bytes: &[u8]) -> Result<Self, String> {
        let fail = |e| format!("JPEG: {e}");
        let mut decoder = JpegDecoder::new(Cursor::new(bytes)).map_err(fail)?;
        let (w, h) = decoder.dimensions();
        check_size(w as usize, h as usize)?;
        let orientation = decoder.orientation().map_err(fail)?;
        let mut page = DynamicImage::from_decoder(decoder).map_err(fail)?;
        page.apply_orientation(orientation);
        let rgb = page.to_rgb8();
        let (w, h) = (rgb.width() as usize, rgb.height() as usize);
        let gray = rgb.pixels().map(|p| paper_value(p.0) as u8).collect();
        let source = if orientation == Orientation::NoTransforms {
            Source {
                mime: "image/jpeg",
                bytes: bytes.to_vec(),
            }
        } else {
            // Uma foto girada só pelos metadados não coincidiria com a leitura.
            Source {
                mime: "image/png",
                bytes: encode_png(w, h, png::ColorType::Rgb, &rgb)?,
            }
        };
        let mut image = Self::new(w, h, gray)?;
        image.source = Some(source);
        Ok(image)
    }

    pub fn from_png(bytes: &[u8]) -> Result<Self, String> {
        let mut decoder = png::Decoder::new(Cursor::new(bytes));
        decoder.set_transformations(png::Transformations::normalize_to_color8());
        let mut reader = decoder.read_info().map_err(|e| format!("PNG: {e}"))?;
        let (w, h) = reader.info().size();
        check_size(w as usize, h as usize)?;
        let mut data = vec![0; reader.output_buffer_size().ok_or("PNG grande demais.")?];
        let info = reader
            .next_frame(&mut data)
            .map_err(|e| format!("PNG: {e}"))?;
        let gray = data[..info.buffer_size()]
            .chunks_exact(info.color_type.samples())
            .map(|pixel| {
                let (value, alpha) = match pixel {
                    [r, g, b, rest @ ..] => (paper_value([*r, *g, *b]), rest.first()),
                    _ => (u32::from(pixel[0]), pixel.get(1)),
                };
                (255 - (255 - value) * u32::from(*alpha.unwrap_or(&255)) / 255) as u8
            })
            .collect();
        let mut image = Self::new(info.width as usize, info.height as usize, gray)?;
        image.source = Some(Source {
            mime: "image/png",
            bytes: bytes.to_vec(),
        });
        Ok(image)
    }

    pub(crate) fn ink(&self, x: usize, y: i32) -> u8 {
        if y < 0 || y >= self.height as i32 || x >= self.width {
            0
        } else {
            255 - self.gray[y as usize * self.width + x]
        }
    }
}
