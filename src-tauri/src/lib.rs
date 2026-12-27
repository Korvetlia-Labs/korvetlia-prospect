mod commands;
mod db;
mod models;
mod repos;
#[cfg(test)]
mod tests;
mod util;

use db::DbState;
use std::sync::Mutex;
use tauri::Manager;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_log::Builder::default().build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .manage(DbState {
            conn: Mutex::new(None),
            db_path: Mutex::new(None),
        })
        .setup(|app| {
            let data_dir = app.path().app_data_dir().expect("app data dir");
            std::fs::create_dir_all(&data_dir).ok();
            let db_path = data_dir.join("korvetlia-prospect.db");
            db::init_db(app.handle(), &db_path).expect("init db");
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::app_info,
            commands::db_status,
            commands::workspace_ensure,
            // contacts
            commands::contacts_list,
            commands::contacts_get,
            commands::contacts_create,
            commands::contacts_update,
            commands::contacts_delete,
            commands::contacts_search,
            // companies
            commands::companies_list,
            commands::companies_create,
            commands::companies_update,
            commands::companies_delete,
            // leads
            commands::leads_list,
            commands::leads_create,
            commands::leads_update,
            commands::leads_delete,
            // pipelines
            commands::pipelines_list,
            commands::pipelines_create,
            commands::pipelines_update,
            commands::pipelines_delete,
            commands::stages_list,
            commands::stages_create,
            // opportunities
            commands::opportunities_list,
            commands::opportunities_create,
            commands::opportunities_update,
            commands::opportunities_move,
            commands::opportunities_delete,
            // activities
            commands::activities_list,
            commands::activities_create,
            commands::activities_update,
            commands::activities_delete,
            // tasks
            commands::tasks_list,
            commands::tasks_create,
            commands::tasks_update,
            commands::tasks_delete,
            // tags
            commands::tags_list,
            commands::tags_create,
            commands::tags_delete,
            // products
            commands::products_list,
            commands::products_create,
            commands::products_update,
            commands::products_delete,
            // proposals
            commands::proposals_list,
            commands::proposals_create,
            // dashboard
            commands::dashboard_stats,
            // search
            commands::global_search,
            // export/import/backup
            commands::export_csv,
            commands::export_tsv,
            commands::export_xlsx,
            commands::export_ods,
            commands::export_json,
            commands::export_pdf,
            commands::import_csv,
            commands::backup_create,
            commands::backup_list,
            commands::backup_restore,
            // settings
            commands::settings_get,
            commands::settings_set,
            commands::advanced::pipeline_ensure_default,
            commands::advanced::stages_update,
            commands::advanced::stages_delete,
            commands::advanced::contacts_duplicates,
            commands::advanced::custom_fields_list,
            commands::advanced::custom_fields_create,
            commands::advanced::custom_fields_delete,
            commands::advanced::custom_field_values_get,
            commands::advanced::custom_field_values_set,
            commands::advanced::entity_tags_list,
            commands::advanced::entity_tags_set,
            commands::advanced::timeline,
            commands::advanced::report_query,
            commands::advanced::export_csv_opts,
            commands::advanced::import_preview,
            commands::advanced::import_data,
            commands::advanced::export_workspace,
            commands::advanced::backup_default_dir,
            commands::advanced::backup_restore_current,
            commands::advanced::db_integrity_check,
            commands::advanced::backup_prune,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
