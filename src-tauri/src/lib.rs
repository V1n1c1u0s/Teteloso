pub mod application;
pub mod domain;
pub mod infrastructure;
pub mod interfaces;

use infrastructure::{
    persistence::encrypted_sqlite::EncryptedDatabase,
    security::database_key::{DatabaseKeyProvider, OsDatabaseKeyProvider},
};
use interfaces::state::AppState;
use tauri::Manager;
use zeroize::Zeroize;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let result = tauri::Builder::default()
        .setup(|app| {
            let database_path = app.path().app_data_dir()?.join("teteloso.sqlite3");
            let key_provider = OsDatabaseKeyProvider;
            let key_result = if database_path.exists() {
                key_provider.get_existing_key()
            } else {
                key_provider.get_or_create_key()
            };
            let mut key = key_result.map_err(std::io::Error::other)?;
            let database_result = EncryptedDatabase::open(database_path, &key);
            key.zeroize();
            let database = database_result.map_err(std::io::Error::other)?;
            app.manage(AppState::new(database.into_shared_connection()));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            interfaces::commands::get_dashboard,
            interfaces::commands::create_task,
            interfaces::commands::update_task_progress,
            interfaces::commands::mark_all_notifications_read
        ])
        .run(tauri::generate_context!());

    if let Err(error) = result {
        eprintln!("teteloso startup failed: {error}");
        std::process::exit(1);
    }
}
