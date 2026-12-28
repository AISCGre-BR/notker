use notker::document::{Format, Revision};
use notker_render::{
    Engraving, Modern, Options, Page, TEXT_FONTS, render_modern, render_page, required_fonts,
};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::ExitCode,
};

const HELP: &str = "Uso: notker-render <entrada> [opções]

Desenha uma partitura .gabc ou .gly como um elemento SVG.

  -o, --output ARQUIVO   salva em ARQUIVO (sem isso, escreve em stdout)
  --piece N              escolhe a peça de uma coleção GLY (padrão: 1)
  --set NOME=VALOR       muda a aparência, por exemplo --set scale=120
  --modern CLAVE         desenha na pauta moderna: treble, treble8 ou bass
  --transpose N          transpõe a partitura moderna em N semitons
  --no-ictus             esconde o ictus na partitura moderna
  --background           pinta o fundo de branco
  --embed-fonts PASTA    embute as fontes lidas da pasta (ex.: ui/fonts)
  --list-fonts           lista as fontes necessárias e termina
  -h, --help             mostra esta ajuda

Sem --embed-fonts, as fontes precisam estar disponíveis onde o SVG for aberto.";

#[derive(Default)]
struct Args {
    input: Option<PathBuf>,
    output: Option<PathBuf>,
    piece: Option<usize>,
    fonts: Option<PathBuf>,
    list_fonts: bool,
    options: Options,
    modern: Option<Modern>,
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("erro: {error}");
            ExitCode::FAILURE
        }
    }
}

fn parse_args() -> Result<Option<Args>, String> {
    let mut args = Args::default();
    let mut rest = std::env::args_os().skip(1);
    while let Some(arg) = rest.next() {
        let name = arg.to_string_lossy().into_owned();
        let mut value = || {
            rest.next()
                .ok_or_else(|| format!("{name} precisa de um valor"))
        };
        match name.as_str() {
            "-h" | "--help" => return Ok(None),
            "-o" | "--output" => args.output = Some(value()?.into()),
            "--embed-fonts" => args.fonts = Some(value()?.into()),
            "--background" => args.options.background = true,
            "--modern" | "--transpose" => {
                let value = value()?.to_string_lossy().into_owned();
                let modern = args.modern.get_or_insert_default();
                modern.set(&name[2..], &value)?;
            }
            "--no-ictus" => args.modern.get_or_insert_default().ictus = false,
            "--list-fonts" => args.list_fonts = true,
            "--piece" => {
                let number = value()?.to_string_lossy().parse().ok();
                let number = number.filter(|n| *n > 0);
                args.piece = Some(number.ok_or("--piece: use um número a partir de 1")?);
            }
            "--set" => {
                let pair = value()?.to_string_lossy().into_owned();
                let (key, value) = pair.split_once('=').ok_or("--set: use NOME=VALOR")?;
                args.options.engraving.set(key, value).map_err(|error| {
                    if Engraving::KEYS.contains(&key) {
                        error
                    } else {
                        format!("{error}\nOpções: {}", Engraving::KEYS.join(", "))
                    }
                })?;
            }
            option if option.starts_with('-') => {
                return Err(format!("opção desconhecida: {option}\n{HELP}"));
            }
            _ if args.input.is_none() => args.input = Some(arg.into()),
            _ => return Err(format!("informe só um arquivo de entrada\n{HELP}")),
        }
    }
    Ok(Some(args))
}

fn run() -> Result<(), String> {
    let Some(mut args) = parse_args()? else {
        return print(HELP);
    };
    let input = args.input.as_deref().ok_or(HELP)?;
    let format = Format::from_path(input).ok_or("a entrada deve ser .gabc ou .gly")?;
    if let Some(output) = &args.output
        && Format::from_path(output).is_some()
    {
        return Err("a saída é um SVG; escolha um nome que não seja de partitura".into());
    }
    let source = fs::read_to_string(input).map_err(|e| reading(input, e))?;
    let revision =
        Revision::parse(format, &source).map_err(|e| format!("{}: {e}", input.display()))?;
    let pages = Page::for_document(&revision.document);
    let piece = args.piece.unwrap_or(1);
    let page = pages
        .get(piece - 1)
        .ok_or_else(|| format!("a peça {piece} não existe; o arquivo tem {}", pages.len()))?;
    if pages.len() > 1 && args.piece.is_none() {
        eprintln!(
            "aviso: o arquivo tem {} peças; use --piece para escolher",
            pages.len()
        );
    }
    let mut fonts = required_fonts(page, &args.options.engraving);
    if args.modern.is_some() {
        fonts.retain(|f| TEXT_FONTS.contains(&f.family) || f.family == "Junicode");
    }
    if args.list_fonts {
        let lines: Vec<_> = fonts
            .iter()
            .map(|f| format!("{}\t{}", f.family, f.file))
            .collect();
        return print(&lines.join("\n"));
    }
    if let Some(folder) = &args.fonts {
        for font in fonts {
            let path = folder.join(font.file);
            let bytes = fs::read(&path).map_err(|e| reading(&path, e))?;
            args.options.fonts.push((font, bytes));
        }
    }
    let svg = match &args.modern {
        Some(modern) => render_modern(page, &args.options, modern, false).concat(),
        None => render_page(page, &args.options),
    };
    match &args.output {
        Some(path) => notker::save(path, &(svg + "\n"))
            .map_err(|e| format!("não foi possível salvar {}: {e}", path.display())),
        None => print(&svg),
    }
}

fn reading(path: &Path, error: io::Error) -> String {
    format!("não foi possível ler {}: {error}", path.display())
}

/// Quem lê a saída pode fechá-la antes do fim, como em `| head`.
fn print(text: &str) -> Result<(), String> {
    match writeln!(io::stdout().lock(), "{text}") {
        Err(error) if error.kind() != io::ErrorKind::BrokenPipe => Err(error.to_string()),
        _ => Ok(()),
    }
}
