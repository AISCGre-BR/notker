//! Registro opcional de uma sessão de teste com usuário.
//! Só grava quando `NOTKER_SESSAO` aponta para um arquivo.

use std::{fs::OpenOptions, io::Write};

/// Acrescenta uma linha JSON ao arquivo. Devolve `false` se a gravação está desligada.
#[tauri::command]
pub fn session_log(line: Option<String>) -> Result<bool, String> {
    let Some(path) = std::env::var_os("NOTKER_SESSAO").filter(|p| !p.is_empty()) else {
        return Ok(false);
    };
    if let Some(line) = line {
        OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .and_then(|mut file| writeln!(file, "{line}"))
            .map_err(|e| format!("não foi possível gravar a sessão: {e}"))?;
    }
    Ok(true)
}
