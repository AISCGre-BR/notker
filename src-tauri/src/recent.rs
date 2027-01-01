//! Lista dos últimos arquivos abertos ou salvos. Uma falha aqui nunca impede o trabalho.
use std::{
    fs,
    path::{Path, PathBuf},
};
use tauri::{AppHandle, Manager};

/// A tela inicial mostra os primeiros; o seletor de cantos do projeto, todos.
const LIMIT: usize = 20;

fn store(app: &AppHandle) -> Option<PathBuf> {
    Some(app.path().app_config_dir().ok()?.join("recentes.json"))
}

pub fn list(app: &AppHandle) -> Vec<PathBuf> {
    store(app)
        .and_then(|path| fs::read(path).ok())
        .and_then(|data| serde_json::from_slice(&data).ok())
        .unwrap_or_default()
}

fn write(app: &AppHandle, files: &[PathBuf]) {
    let (Some(path), Ok(data)) = (store(app), serde_json::to_vec(files)) else {
        return;
    };
    if let Some(folder) = path.parent() {
        let _ = fs::create_dir_all(folder);
    }
    let _ = notker::save_bytes(&path, &data);
}

fn first(mut files: Vec<PathBuf>, path: &Path) -> Vec<PathBuf> {
    files.retain(|other| other != path);
    files.insert(0, path.to_owned());
    files.truncate(LIMIT);
    files
}

pub fn remember(app: &AppHandle, path: &Path) {
    write(app, &first(list(app), path));
}

/// Esquece a lista. Os arquivos continuam onde estão.
pub fn clear(app: &AppHandle) -> std::io::Result<()> {
    match store(app).map(fs::remove_file) {
        Some(Err(e)) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

pub fn forget(app: &AppHandle, path: &Path) {
    let mut files = list(app);
    files.retain(|other| other != path);
    write(app, &files);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_latest_file_comes_first_without_repetition() {
        let mut files = Vec::new();
        for name in ["a", "b", "a", "c"] {
            files = first(files, Path::new(name));
        }
        let names: Vec<_> = files.iter().map(|p| p.to_str().unwrap()).collect();
        assert_eq!(names, ["c", "a", "b"]);
        for name in 0..LIMIT * 2 {
            files = first(files, Path::new(&name.to_string()));
        }
        assert_eq!(files.len(), LIMIT);
    }
}
