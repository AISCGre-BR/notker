#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod clean;
mod edit;
mod editor;
mod feedback;
mod files;
mod fonts;
mod gregobase;
mod lyrics;
mod modern;
mod omr;
mod passage;
#[cfg(target_os = "linux")]
mod pinch;
mod provenance;
mod recent;
mod session;
mod source;
mod tools;
mod text_tools;

use tauri::{Emitter, Manager};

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
            #[cfg(target_os = "linux")]
            if let Some(window) = _app.get_webview_window("main") {
                pinch::forward(&window)?;
            }
            Ok(())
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
            gregobase::gregobase_search,
            gregobase::gregobase_preview,
            gregobase::gregobase_open,
            gregobase::reset_memory,
            fonts::system_fonts,
            fonts::system_font,
            files::incoming_file,
            files::open_file,
            files::open_recent,
            omr::take_reference,
            omr::recognize_page,
            omr::open_transcription,
            files::recent_files,
            files::print_files,
            files::save_score,
            files::export_score,
            files::export_latex,
            files::confirm_discard,
            editor::start_document,
            editor::recovery_text,
            editor::restore_recovery,
            editor::history,
            editor::gabc_source,
            text_tools::format_gabc,
            text_tools::gabc_diagnostics,
            text_tools::clean_gabc,
            editor::apply_gabc,
            editor::set_metadata,
            edit::edit_note,
            edit::preview_step,
            edit::insert_note,
            passage::edit_passage,
            tools::change_score,
            tools::erase_elements,
            lyrics::set_lyrics,
            modern::modern_score,
        ])
        .run(tauri::generate_context!())
        .expect("Não foi possível iniciar o Notker");
}
