#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod clean;
mod edit;
mod editor;
mod feedback;
mod folio_print;
mod files;
mod fonts;
mod gregobase;
mod git;
mod legacy_project;
mod lyrics;
mod modern;
mod maestro;
mod omr;
mod passage;
#[cfg(target_os = "linux")]
mod pinch;
mod project;
mod provenance;
mod recent;
mod session;
mod source;
mod text_tools;
mod tools;
mod updates;

use tauri::{Emitter, Manager};

static LANGUAGE: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);
fn language() -> &'static str {
    match LANGUAGE.load(std::sync::atomic::Ordering::Relaxed) {
        1 => "en",
        2 => "it",
        _ => "pt-BR",
    }
}
#[tauri::command]
fn set_language(language: String) {
    let id = match language.as_str() {
        "en" => 1,
        "it" => 2,
        _ => 0,
    };
    LANGUAGE.store(id, std::sync::atomic::Ordering::Relaxed);
}

fn main() {
    let folder = std::env::current_dir().unwrap_or_default();
    let mut builder = tauri::Builder::default();
    // Uma segunda abertura entrega o arquivo à janela existente. Duas cópias do app
    // disputariam a mesma cópia de recuperação. Em desenvolvimento, `cargo run`
    // precisa abrir mesmo com a versão instalada em uso.
    if !cfg!(debug_assertions) {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, args, folder| {
            let args = args.into_iter().map(Into::into);
            app.state::<files::Incoming>()
                .replace(files::Incoming::from_args(args, folder.as_ref()));
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
            let _ = app.emit("incoming-file", ());
        }));
    }
    builder
        .setup(|_app| {
            feedback::record_panics(_app.handle().clone());
            #[cfg(target_os = "linux")]
            if let Some(window) = _app.get_webview_window("main") {
                pinch::forward(&window)?;
            }
            Ok(())
        })
        .register_uri_scheme_protocol("folio", |context, _| {
            folio_print::serve(context.app_handle())
        })
        .manage(folio_print::Composed::default())
        .on_window_event(|window, event| {
            // A janela de impressão do folheto não mantém o app aberto.
            if window.label() == "main" && matches!(event, tauri::WindowEvent::Destroyed) {
                window.app_handle().exit(0);
            }
            if let tauri::WindowEvent::DragDrop(tauri::DragDropEvent::Drop { paths, .. }) = event {
                match files::dropped_path(paths) {
                    Ok(Some(path)) => {
                        window.state::<files::Incoming>().set_path(path);
                        let _ = window.emit("incoming-file", ());
                    }
                    Ok(None) => {}
                    Err(message) => { let _ = window.emit("file-drop-error", message); }
                }
            }
        })
        .plugin(tauri_plugin_dialog::init())
        .manage(editor::SharedEditor::default())
        .manage(passage::Clipboard::default())
        .manage(gregobase::Cache::default())
        .manage(files::Incoming::from_args(std::env::args_os(), &folder))
        .manage(omr::Reference::default())
        .invoke_handler(tauri::generate_handler![
            session::session_log,
            feedback::open_mail,
            feedback::internal_failures,
            updates::check_updates,
            updates::open_update_link,
            gregobase::gregobase_search,
            gregobase::gregobase_preview,
            gregobase::gregobase_open,
            gregobase::reset_memory,
            git::git_document,
            git::git_line_blame,
            fonts::system_fonts,
            fonts::system_font,
            set_language,
            files::incoming_file,
            files::open_dropped_copy,
            files::open_file,
            files::open_recent,
            omr::take_reference,
            omr::recognize_page,
            omr::open_transcription,
            files::recent_files,
            files::print_files,
            files::save_score,
            files::default_score_folder,
            files::choose_score_folder,
            files::export_score,
            files::export_latex,
            files::export_gabc_compatible,
            files::confirm_discard,
            editor::start_document,
            editor::recovery_text,
            editor::restore_recovery,
            editor::history,
            editor::editor_view,
            project::neume_file,
            project::project_change,
            project::project_booklet,
            project::project_folio,
            project::project_add_recent,
            gregobase::project_add_gregobase,
            folio_print::folio_pdf,
            folio_print::folio_page,
            folio_print::folio_print_dialog,
            maestro::maestro_change,
            project::project_import,
            files::export_collection,
            editor::gabc_source,
            text_tools::format_gabc,
            text_tools::gabc_diagnostics,
            text_tools::clean_gabc,
            files::offer_clean,
            editor::apply_gabc,
            editor::set_metadata,
            edit::edit_note,
            edit::preview_step,
            edit::insert_note,
            passage::edit_passage,
            tools::change_score,
            tools::erase_elements,
            lyrics::set_lyrics,
            lyrics::set_chord,
            modern::modern_score,
        ])
        .build(tauri::generate_context!())
        .expect("Não foi possível iniciar o Notker")
        .run(|_app, _event| {
            // O Finder entrega URLs, inclusive quando a janela já está aberta.
            #[cfg(target_os = "macos")]
            if let tauri::RunEvent::Opened { urls } = _event
                && let Some(path) = urls.iter().find_map(|url| url.to_file_path().ok())
            {
                _app.state::<files::Incoming>().set_path(path);
                let _ = _app.emit("incoming-file", ());
            }
        });
}
