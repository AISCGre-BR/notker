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
