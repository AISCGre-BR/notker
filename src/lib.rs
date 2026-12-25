//! Leitura, gravação e conversão entre os formatos de canto gregoriano GABC e GLY.
pub mod conversion;
pub mod document;
pub mod gabc;
pub mod gly;
pub mod music;

use std::{fs, io, path::Path};

/// Substitui o destino só depois da escrita completa e não segue um
/// eventual link simbólico do destino para o arquivo de origem.
pub fn save(target: &Path, text: &str) -> io::Result<()> {
    save_bytes(target, text.as_bytes())
}

pub fn save_bytes(target: &Path, bytes: &[u8]) -> io::Result<()> {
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
    .and_then(|_| fs::rename(&temp, target));
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}
