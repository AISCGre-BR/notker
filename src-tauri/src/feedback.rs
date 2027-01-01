use tauri::Manager;
/// O app encerra numa falha interna (`panic = "abort"`): ela fica num arquivo
/// para entrar no relato depois de reiniciar.
pub fn record_panics(app: tauri::AppHandle) {
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        default(info);
        if let Some(path) = failures_file(&app) {
            let time = std::time::UNIX_EPOCH.elapsed().map_or(0, |d| d.as_secs());
            let previous = std::fs::read_to_string(&path).unwrap_or_default();
            let mut lines: Vec<_> = previous.lines().rev().take(9).collect();
            lines.reverse();
            let text = info.to_string().replace('\n', " ");
            let line = format!("unix {time} v{} — {text}", env!("CARGO_PKG_VERSION"));
            lines.push(&line);
            let _ = path.parent().map(std::fs::create_dir_all);
            let _ = std::fs::write(&path, lines.join("\n"));
        }
    }));
}
fn failures_file(app: &tauri::AppHandle) -> Option<std::path::PathBuf> {
    app.path().app_data_dir().ok().map(|p| p.join("falhas.log"))
}
#[tauri::command]
pub fn internal_failures(app: tauri::AppHandle) -> String {
    failures_file(&app)
        .and_then(|p| std::fs::read_to_string(p).ok())
        .unwrap_or_default()
}

/// Abre o programa de e-mail com o relato. Outros endereços são recusados.
#[tauri::command]
pub async fn open_mail(url: String) -> Result<(), String> {
    if !is_mail(&url) {
        return Err("Endereço de e-mail inválido.".into());
    }
    tauri_plugin_opener::open_url(url, None::<&str>)
        .map_err(|_| "Não foi possível abrir o programa de e-mail.".into())
}

fn is_mail(url: &str) -> bool {
    url.starts_with("mailto:") && !url.chars().any(|c| c.is_control() || c.is_whitespace())
}

#[cfg(test)]
mod tests {
    use super::is_mail;

    #[test]
    fn accepts_only_mail() {
        assert!(is_mail("mailto:a@example.org?subject=Notker&body=a%0D%0Ab"));
        assert!(!is_mail("https://example.org"));
        assert!(!is_mail("file:///etc/passwd"));
        assert!(!is_mail("mailto:a@example.org\n--x"));
    }
}
