use std::sync::{Arc, Mutex};

use chrono::{Local, NaiveDateTime};
use rusqlite::Connection;

#[derive(Clone)]
pub struct AppState {
    pub connection: Arc<Mutex<Connection>>,
    test_now: Option<NaiveDateTime>,
}

impl AppState {
    pub fn new(connection: Arc<Mutex<Connection>>) -> Self {
        Self {
            connection,
            test_now: None,
        }
    }

    pub fn with_test_clock(connection: Arc<Mutex<Connection>>, test_now: NaiveDateTime) -> Self {
        Self {
            connection,
            test_now: Some(test_now),
        }
    }

    pub fn now(&self) -> NaiveDateTime {
        self.test_now.unwrap_or_else(|| Local::now().naive_local())
    }
}
