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
    tauri::Builder::default()
        .setup(|app| {
            let database_path = app.path().app_data_dir()?.join("teteloso.sqlite3");
            let mut key = OsDatabaseKeyProvider
                .get_or_create_key()
                .map_err(std::io::Error::other)?;
            let database_result = EncryptedDatabase::open(database_path, &key);
            key.zeroize();
            let database = database_result.map_err(std::io::Error::other)?;
            app.manage(AppState::new(database.into_shared_connection()));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            interfaces::commands::get_dashboard,
            interfaces::commands::mark_all_notifications_read
        ])
        .run(tauri::generate_context!())
        .expect("failed to run teteloso");
}
