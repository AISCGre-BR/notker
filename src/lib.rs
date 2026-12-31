//! Leitura, gravação e conversão entre os formatos de canto gregoriano GABC e GLY.
pub mod conversion;
pub mod document;
pub mod gabc;
pub mod gly;
pub mod chords;
pub mod maestro;
pub mod music;

use std::{fs, io, path::Path};

/// Substitui o destino só depois da escrita completa e não segue um
/// eventual link simbólico do destino para o arquivo de origem.
pub fn save(target: &Path, text: &str) -> io::Result<()> {
    save_bytes(target, text.as_bytes())
}

pub fn save_bytes(target: &Path, bytes: &[u8]) -> io::Result<()> {
    save_bytes_checked(target, bytes, || Ok(()))
}

/// A verificação final acontece após escrever/sincronizar o temporário, imediatamente
/// antes da troca. Se o destino mudou desde a leitura, o chamador pode vetar a troca.
/// Não é um bloqueio contra processos externos que escrevam simultaneamente.
pub fn save_bytes_checked(
    target: &Path,
    bytes: &[u8],
    check: impl FnOnce() -> io::Result<()>,
) -> io::Result<()> {
    use io::Write;
    let temp = target.with_added_extension(format!("{}.tmp", std::process::id()));
    let mut file = fs::File::create_new(&temp)?;
    // Conserve as permissões do arquivo substituído e só o troque depois
    // que o conteúdo novo estiver no disco.
    let result = match fs::symlink_metadata(target) {
        Ok(old) if old.is_file() => file.set_permissions(old.permissions()),
        _ => Ok(()),
    }
    .and_then(|_| file.write_all(bytes))
    .and_then(|_| file.sync_all())
    .and_then(|_| check())
    .and_then(|_| fs::rename(&temp, target));
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checked_save_veto_keeps_the_other_process_content_and_removes_the_temporary_file() {
        let path =
            std::env::temp_dir().join(format!("notker-checked-save-{}.gabc", std::process::id()));
        fs::write(&path, b"original").unwrap();
        let result = save_bytes_checked(&path, b"notker", || {
            fs::write(&path, b"external")?;
            Err(io::Error::other("conflict"))
        });
        assert_eq!(result.unwrap_err().to_string(), "conflict");
        assert_eq!(fs::read(&path).unwrap(), b"external");
        assert!(
            !path
                .with_added_extension(format!("{}.tmp", std::process::id()))
                .exists()
        );
        fs::remove_file(path).unwrap();
    }
}
