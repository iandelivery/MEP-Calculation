pub mod electrical;
pub mod project;
pub mod tables;

#[cfg(feature = "tauri")]
pub mod commands;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
#[cfg(feature = "tauri")]
pub fn run() {
    use commands::calc_commands as cc;
    use commands::project_commands as pc;

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(commands::default_state())
        .invoke_handler(tauri::generate_handler![
            pc::new_project,
            pc::open_project,
            pc::save_project,
            pc::save_project_as,
            pc::close_project,
            pc::get_project,
            cc::calc_load_classification,
            cc::calc_panel,
            cc::select_wire_size,
            cc::select_rating,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
