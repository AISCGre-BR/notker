//! A peça na pauta moderna, desenhada pela biblioteca `notker-render`.
use crate::editor::SharedEditor;
use notker_render::{Modern, Options, Page, render_modern_marked};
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

fn draw_marked(
    page: &Page,
    options: &Settings,
    engraving: &Settings,
    marks: &[notker::maestro::Draft],
) -> Result<Vec<String>, String> {
    let mut modern = Modern::default();
    for (key, value) in options {
        modern.set(key, &text(value))?;
    }
    let mut settings = Options::default();
    for (key, value) in engraving {
        // Uma fonte do sistema não tem medidas na biblioteca. Vale a fonte padrão.
        let _ = settings.engraving.set(key, &text(value));
    }
    Ok(render_modern_marked(page, &settings, &modern, true, marks))
}

/// Uma página A4 em SVG por item.
#[tauri::command]
pub fn modern_score(
    editor: State<'_, SharedEditor>,
    piece: usize,
    options: Settings,
    engraving: Settings,
    include_maestro: Option<bool>,
) -> Result<Vec<String>, String> {
    let revision = editor.lock().map_err(|e| e.to_string())?.revision();
    let score = revision.document.scores().nth(piece);
    let marks = if include_maestro.unwrap_or(false) {
        revision
            .maestro_views()
            .into_iter()
            .nth(piece)
            .unwrap_or_default()
            .into_iter()
            .filter(|m| m.active)
            .map(|m| m.draft)
            .collect::<Vec<_>>()
    } else {
        vec![]
    };
    draw_marked(
        &Page::from(score.ok_or("Peça inexistente.")?),
        &options,
        &engraving,
        &marks,
    )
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
        let pages = draw_marked(&page, &options, &style, &[]).unwrap();
        assert_eq!(pages.len(), 1);
        assert!(pages[0].contains("#123456") && pages[0].contains("Latin Modern Roman"));
        let wrong = settings(json!({"modern": "alto"}));
        assert!(draw_marked(&page, &wrong, &style, &[]).is_err());
    }
}
