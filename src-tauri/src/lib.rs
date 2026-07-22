pub mod electrical;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
#[cfg(feature = "tauri")]
pub fn run() {
    use electrical::commands::calc_commands as cc;
    use electrical::commands::circuit_commands as cic;
    use electrical::commands::project_commands as pc;
    use electrical::commands::query_commands as qc;
    use electrical::commands::ref_commands as rc;
    use electrical::commands::tree_commands as tc;

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(electrical::commands::default_state())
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
            tc::get_tree,
            tc::create_node,
            tc::get_node,
            tc::update_node,
            tc::delete_node,
            tc::move_node,
            tc::reorder_children,
            rc::create_ref,
            rc::update_ref,
            rc::delete_ref,
            cic::get_circuit,
            cic::get_circuits_by_panel,
            cic::update_circuit,
            qc::enrich_derived_fields,
            qc::validate_project,
            qc::get_downstream_fixtures,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
