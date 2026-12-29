//! Gera o modelo na saída padrão a partir de pares imagem + anotações.
use notker_omr::{Image, NabcModel, Region, Tradition};
use std::{env, fs};

fn main() -> Result<(), String> {
    let mut args = env::args_os().skip(1);
    if args.len() == 0 || !args.len().is_multiple_of(2) {
        return Err("Uso: train imagem.jpg rotulos.tsv [imagem2.jpg rotulos2.tsv ...]".into());
    }
    let mut model = NabcModel::default();
    while let Some(path) = args.next() {
        let image = Image::from_bytes(&fs::read(&path).map_err(|e| e.to_string())?)?;
        let labels = fs::read_to_string(args.next().unwrap()).map_err(|e| e.to_string())?;
        for (i, row) in labels.lines().enumerate() {
            if row.trim().is_empty() || row.trim_start().starts_with('#') {
                continue;
            }
            let error = || format!("Anotação inválida na linha {} de {:?}.", i + 1, path);
            let fields: Vec<_> = row.split_whitespace().collect();
            let [tradition, code, gap, x, y, right, bottom] = fields.as_slice() else {
                return Err(error());
            };
            let t = match *tradition {
                "gall" => Tradition::Gall,
                "laon" => Tradition::Laon,
                _ => return Err(error()),
            };
            let number = |v: &str| v.parse().map_err(|_| error());
            let r = Region {
                left: number(x)?,
                top: number(y)?,
                right: number(right)?,
                bottom: number(bottom)?,
            };
            model
                .learn(&image, t, code, gap.parse().map_err(|_| error())?, r)
                .map_err(|e| format!("{} {e}", error()))?;
        }
    }
    print!("{}", model.encode());
    Ok(())
}
