#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod edit;
mod editor;
mod files;
mod gregobase;
mod lyrics;
mod passage;
mod score;
mod session;
mod source;
mod tools;

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(editor::SharedEditor::default())
        .manage(passage::Clipboard::default())
        .manage(gregobase::Cache::default())
        .invoke_handler(tauri::generate_handler![
            session::session_log,
            gregobase::gregobase_search,
            gregobase::gregobase_open,
            files::startup_file,
            files::open_file,
            files::print_files,
            files::save_as,
            files::export_score,
            files::export_latex,
            files::confirm_discard,
            editor::start_document,
            editor::recovery_text,
            editor::restore_recovery,
            editor::history,
            editor::gabc_source,
            editor::apply_gabc,
            editor::set_metadata,
            edit::edit_note,
            edit::preview_step,
            edit::insert_note,
            passage::edit_passage,
            tools::change_score,
            lyrics::set_lyrics,
        ])
        .run(tauri::generate_context!())
        .expect("Não foi possível iniciar o Notker");
}
