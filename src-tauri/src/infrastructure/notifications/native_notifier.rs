use tauri::{AppHandle, Runtime};
use tauri_plugin_notification::NotificationExt;

use crate::application::ports::{ApplicationError, NativeNotificationDispatcher};

pub struct TauriNativeNotificationDispatcher<R: Runtime> {
    app: AppHandle<R>,
}

impl<R: Runtime> TauriNativeNotificationDispatcher<R> {
    pub fn new(app: AppHandle<R>) -> Self {
        Self { app }
    }
}

impl<R: Runtime> NativeNotificationDispatcher for TauriNativeNotificationDispatcher<R> {
    fn send(&self, title: &str, body: &str) -> Result<(), ApplicationError> {
        self.app
            .notification()
            .builder()
            .title(title)
            .body(body)
            .show()
            .map_err(|error| ApplicationError::Repository(error.to_string()))
    }
}
