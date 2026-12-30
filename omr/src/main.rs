use notker_omr::{Image, Lyrics, NabcHeights, NabcModel, Options, recognize_with};
use std::{
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::ExitCode,
};

const HELP: &str = "Uso: notker-omr <imagem.png|.jpg> [opções]

Lê uma partitura gregoriana impressa em pautas de quatro linhas.
Produz um rascunho GABC para revisão, sem enviar a imagem pela internet.
Cria sempre um SVG com a imagem original e, por cima, a leitura em vermelho.

  -o, --output ARQUIVO    salva em um novo arquivo .gabc (padrão: stdout)
  --overlay ARQUIVO       escolhe o nome do SVG de conferência. Sem isso, ele fica ao
                          lado do .gabc ou, sem -o, na pasta atual
  --no-lyrics             omite a leitura automática da letra
  --lyrics ARQUIVO        usa texto UTF-8 silabado, como Ky-ri-e e-le-i-son
  --split PASTA           cria uma pasta nova com um GABC por peça ou fragmento
  --nabc-model ARQUIVO    acrescenta amostras treinadas às fontes NABC
  --nabc                  exporta hipóteses NABC do Triplex (experimental)
  --nabc-heights MODO     auto (padrão), off ou novum (Laon acima)
  --laon-below            considera Laon embaixo e São Galo em cima
  --verbose               mostra coordenadas e semelhanças em stderr
  -h, --help              mostra esta ajuda";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("erro: {e}");
            ExitCode::FAILURE
        }
    }
}
/// Um nome livre: uma leitura nova nunca apaga a imagem de outra.
fn review_path(image: &Path, output: Option<&Path>) -> PathBuf {
    let base = match output {
        Some(path) => path.with_extension(""),
        None => {
            let mut name = image.file_stem().unwrap_or_default().to_owned();
            name.push("-leitura");
            name.into()
        }
    };
    (1..)
        .map(|n| {
            let mut name = base.clone().into_os_string();
            if n > 1 {
                name.push(format!("-{n}"));
            }
            name.push(".svg");
            PathBuf::from(name)
        })
        .find(|path| !path.exists())
        .unwrap()
}
fn run() -> Result<(), String> {
    let mut args = env::args_os().skip(1);
    let (mut file, mut output, mut lyrics) = (None, None, None);
    let mut overlay = None;
    let mut split = None;
    let mut model_path = None;
    let mut options = Options::default();
    let (mut skip, mut verbose) = (false, false);
    while let Some(arg) = args.next() {
        let name = arg.to_string_lossy();
        let mut value = || {
            args.next()
                .map(PathBuf::from)
                .ok_or_else(|| format!("Falta o arquivo de {name}."))
        };
        match name.as_ref() {
            "-h" | "--help" => {
                println!("{HELP}");
                return Ok(());
            }
            "-o" | "--output" => output = Some(value()?),
            "--overlay" => overlay = Some(value()?),
            "--no-lyrics" => skip = true,
            "--lyrics" => lyrics = Some(value()?),
            "--split" => split = Some(value()?),
            "--nabc-model" => model_path = Some(value()?),
            "--nabc" => options.export_nabc = true,
            "--nabc-heights" => {
                options.nabc_heights = match value()?.to_str() {
                    Some("auto") => NabcHeights::Auto,
                    Some("off") => NabcHeights::Off,
                    Some("novum") => NabcHeights::Novum,
                    _ => return Err("Alturas NABC: use auto, off ou novum.".into()),
                }
            }
            "--laon-below" => options.laon_below = true,
            "--verbose" => verbose = true,
            s if s.starts_with('-') => return Err(format!("Opção desconhecida: {s}")),
            _ if file.is_none() => file = Some(PathBuf::from(arg)),
            _ => return Err("Informe uma única imagem.".into()),
        }
    }
    if skip && lyrics.is_some() {
        return Err("Escolha --lyrics ou --no-lyrics.".into());
    }
    let read = |path: &PathBuf| fs::read(path).map_err(|e| format!("{}: {e}", path.display()));
    let file = file.ok_or(HELP)?;
    let bytes = read(&file)?;
    let text = lyrics.as_ref().map(read).transpose()?;
    let mode = match &text {
        Some(b) => Lyrics::Supplied(std::str::from_utf8(b).map_err(|_| "Letra fora de UTF-8.")?),
        None if skip => Lyrics::Skip,
        None => Lyrics::Auto,
    };
    let image = Image::from_bytes(&bytes)?;
    let model = model_path
        .map(|p| {
            NabcModel::decode(&fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?)
        })
        .transpose()?;
    options.nabc_model = model.as_ref();
    options.lyrics = mode;
    let result = recognize_with(&image, options)?;
    for (path, ext) in [(&output, "gabc"), (&overlay, "svg")] {
        if let Some(p) = path {
            if !p.extension().is_some_and(|e| e.eq_ignore_ascii_case(ext)) {
                return Err(format!("Use a extensão .{ext} para {}.", p.display()));
            }
            if p.exists() {
                return Err(format!("O arquivo {} já existe.", p.display()));
            }
        }
    }
    if let Some(dir) = split {
        fs::create_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        for (i, piece) in result.pieces.iter().enumerate() {
            let file = dir.join(format!("{:02}.gabc", i + 1));
            fs::File::create_new(&file)
                .and_then(|mut f| f.write_all(piece.gabc.as_bytes()))
                .map_err(|e| format!("{}: {e}", file.display()))?;
            eprintln!(
                "{} · pautas {} a {}",
                file.display(),
                piece.systems.start + 1,
                piece.systems.end
            );
        }
    }
    let path = overlay.unwrap_or_else(|| review_path(&file, output.as_deref()));
    let svg = result.overlay_svg(&image)?;
    fs::File::create_new(&path)
        .and_then(|mut f| f.write_all(svg.as_bytes()))
        .map_err(|e| format!("{}: {e}", path.display()))?;
    eprintln!("Imagem com a leitura em vermelho: {}", path.display());
    for w in &result.warnings {
        eprintln!("{w}")
    }
    if verbose {
        for s in &result.systems {
            if s.starts_piece {
                eprintln!("Início de peça ou fragmento");
            }
            eprintln!(
                "Pauta y={:.1}, entrelinha={:.1}, clave={}",
                s.staff.top,
                s.staff.gap,
                s.clef.as_deref().unwrap_or("?")
            );
            if let Some(t) = &s.triplex {
                eprintln!(
                    "Triplex: Laon {}, São Galo {}, texto {} em y={}",
                    t.laon.len(),
                    t.gall.len(),
                    t.text.len(),
                    t.baseline
                );
                for a in &s.ancient {
                    eprintln!(
                        "  {} x={}-{} y={}-{} {} {:.2} {} {}",
                        a.tradition.label(),
                        a.region.left,
                        a.region.right,
                        a.region.top,
                        a.region.bottom,
                        a.export_code(),
                        a.similarity,
                        a.group.map_or_else(
                            || "apenas visual".to_string(),
                            |i| format!("grupo {}", i + 1)
                        ),
                        if a.contextual {
                            "contexto da faixa"
                        } else if a.trained {
                            "amostra"
                        } else {
                            "fonte"
                        }
                    );
                }
            }
            for m in &s.marks {
                eprintln!(
                    "  x={}-{}   {}   {:.2}",
                    m.left, m.right, m.code, m.similarity
                );
            }
            for c in &s.characters {
                eprintln!(
                    "  x={}-{}   {}   {:.2}",
                    c.left, c.right, c.ch, c.similarity
                );
            }
        }
    }
    eprintln!(
        "{} pauta(s). Revise notas, sinais e letra no editor.",
        result.systems.len()
    );
    let mut out: Box<dyn Write> = if let Some(path) = output {
        Box::new(fs::File::create_new(&path).map_err(|e| format!("{}: {e}", path.display()))?)
    } else {
        Box::new(io::stdout().lock())
    };
    out.write_all(result.gabc.as_bytes())
        .and_then(|_| out.flush())
        .map_err(|e| e.to_string())
}
