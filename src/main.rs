use notker::document::{Format, Revision};
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::ExitCode,
};

const HELP: &str = "Uso: notker <entrada> [saída]
     notker <entrada> -o <saída>

Entrada e saída aceitam .gabc e .gly. Sem saída, salva no outro formato.
Escolha um destino diferente da entrada. Uma saída individual existente será substituída.
Coleções GLY geram um GABC por peça (_1, _2, ...), sem substituir arquivos existentes.";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("erro: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let (source, target) = match args.as_slice() {
        [arg] if arg == "-h" || arg == "--help" => {
            println!("{HELP}");
            return Ok(());
        }
        [input] => {
            let source = Path::new(input);
            let extension = if Format::from_path(source) == Some(Format::Gly) {
                "gabc"
            } else {
                "gly"
            };
            (source, source.with_extension(extension))
        }
        [input, output] => (Path::new(input), output.into()),
        [input, flag, output] if flag == "-o" || flag == "--output" => {
            (Path::new(input), output.into())
        }
        _ => return Err(HELP.into()),
    };
    let input_format = Format::from_path(source)
        .ok_or_else(|| format!("a entrada deve ser .gabc ou .gly\n{HELP}"))?;
    let output_format = Format::from_path(&target)
        .ok_or_else(|| format!("a saída deve ser .gabc ou .gly\n{HELP}"))?;
    if same_file(source, &target) {
        return Err("escolha uma saída diferente do arquivo de entrada".into());
    }
    let content = fs::read_to_string(source)
        .map_err(|err| format!("não foi possível ler {}: {err}", source.display()))?;
    let revision = Revision::parse(input_format, &content)
        .map_err(|err| format!("{}: {err}", source.display()))?;
    let output = revision
        .write(output_format)
        .map_err(|err| format!("{}: {err}", source.display()))?;
    for warning in output.warnings {
        eprintln!(
            "aviso: {}:{}: {}",
            source.display(),
            warning.line,
            warning.message
        );
    }
    let paths = output_paths(target, output.files.len());
    if paths.len() > 1 {
        for path in &paths {
            if path.exists() {
                return Err(format!(
                    "a saída numerada {} já existe. Escolha outro nome para a coleção",
                    path.display()
                ));
            }
        }
    }
    for (path, text) in paths.iter().zip(output.files) {
        notker::save(path, &text)
            .map_err(|err| format!("não foi possível salvar {}: {err}", path.display()))?;
        println!("Salvo em {}", path.display());
    }
    Ok(())
}

fn output_paths(target: PathBuf, count: usize) -> Vec<PathBuf> {
    if count == 1 {
        return vec![target];
    }
    // Usar a ordem das peças evita que um campo 'id' defina um caminho de saída.
    (1..=count)
        .map(|number| {
            let mut name = target.file_stem().unwrap().to_owned();
            name.push(format!("_{number}.gabc"));
            target.with_file_name(name)
        })
        .collect()
}

fn same_file(source: &Path, target: &Path) -> bool {
    match (source.canonicalize(), target.canonicalize()) {
        (Ok(input), Ok(output)) => input == output,
        _ => source == target,
    }
}
