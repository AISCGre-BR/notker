//! A peça na pauta moderna, desenhada pela biblioteca `notker-render`.
use crate::editor::SharedEditor;
use notker_render::{Modern, Options, Page, render_modern};
use serde_json::Value;
use std::collections::HashMap;
use tauri::State;

type Settings = HashMap<String, Value>;

fn text(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

fn draw(page: &Page, options: &Settings, engraving: &Settings) -> Result<Vec<String>, String> {
    let mut modern = Modern::default();
    for (key, value) in options {
        modern.set(key, &text(value))?;
    }
    let mut settings = Options::default();
    for (key, value) in engraving {
        // Uma fonte do sistema não tem medidas na biblioteca. Vale a fonte padrão.
        let _ = settings.engraving.set(key, &text(value));
    }
    Ok(render_modern(page, &settings, &modern, true))
}

/// Uma página A4 em SVG por item.
#[tauri::command]
pub fn modern_score(
    editor: State<'_, SharedEditor>,
    piece: usize,
    options: Settings,
    engraving: Settings,
) -> Result<Vec<String>, String> {
    let revision = editor.lock().map_err(|e| e.to_string())?.revision();
    let score = revision.document.scores().nth(piece);
    draw(&Page::from(score.ok_or("Peça inexistente.")?), &options, &engraving)
}

#[cfg(test)]
mod tests {
    use super::*;
    use notker::document::{Format, Revision};
    use serde_json::{from_value, json};

    #[test]
    fn the_editor_settings_reach_the_modern_staff() {
        let revision = Revision::parse(Format::Gabc, "%%\n(c4) A(gh) (::)").unwrap();
        let page = Page::from(revision.document.scores().next().unwrap());
        let settings = |value| from_value::<Settings>(value).unwrap();
        let options = settings(json!({"modern": "bass", "transpose": 2, "ictus": false}));
        let style = settings(json!({
            "scale": 120, "musicColor": "#123456", "textFont": "Fonte do sistema", "version": 3,
        }));
        let pages = draw(&page, &options, &style).unwrap();
        assert_eq!(pages.len(), 1);
        assert!(pages[0].contains("#123456") && pages[0].contains("Latin Modern Roman"));
        let wrong = settings(json!({"modern": "alto"}));
        assert!(draw(&page, &wrong, &style).is_err());
    }
}
