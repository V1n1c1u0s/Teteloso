use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
};

use chrono::{Local, NaiveDateTime};
use rusqlite::Connection;

#[derive(Clone)]
pub struct AppState {
    pub connection: Arc<Mutex<Connection>>,
    backups_dir: PathBuf,
    test_now: Option<NaiveDateTime>,
    allow_exit: Arc<AtomicBool>,
}

impl AppState {
    pub fn new(connection: Arc<Mutex<Connection>>, backups_dir: PathBuf) -> Self {
        Self {
            connection,
            backups_dir,
            test_now: None,
            allow_exit: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn with_test_clock(
        connection: Arc<Mutex<Connection>>,
        backups_dir: PathBuf,
        test_now: NaiveDateTime,
    ) -> Self {
        Self {
            connection,
            backups_dir,
            test_now: Some(test_now),
            allow_exit: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn now(&self) -> NaiveDateTime {
        self.test_now.unwrap_or_else(|| Local::now().naive_local())
    }

    pub fn backups_dir(&self) -> &PathBuf {
        &self.backups_dir
    }

    pub fn request_exit(&self) {
        self.allow_exit.store(true, Ordering::SeqCst);
    }

    pub fn is_exit_requested(&self) -> bool {
        self.allow_exit.load(Ordering::SeqCst)
    }
}
