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
        #[cfg(target_os = "macos")]
        {
            if macos::send_bundle_notification(title, body)? {
                return Ok(());
            }
        }

        self.app
            .notification()
            .builder()
            .title(title)
            .body(body)
            .show()
            .map_err(|error| ApplicationError::Repository(error.to_string()))
    }
}

#[cfg(target_os = "macos")]
pub fn init_macos_notifications<F: Fn() + Send + Sync + 'static>(on_click: F) {
    macos::init(on_click);
}

#[cfg(not(target_os = "macos"))]
pub fn init_macos_notifications<F: Fn() + Send + Sync + 'static>(_on_click: F) {}

#[cfg(target_os = "macos")]
mod macos {
    use std::{
        env,
        path::Path,
        sync::{mpsc, Mutex, OnceLock},
        time::Duration,
    };

    use block2::RcBlock;
    use objc2::{
        define_class, msg_send,
        rc::Retained,
        runtime::{Bool, ProtocolObject},
        AllocAnyThread,
    };
    use objc2_foundation::{NSBundle, NSError, NSObject, NSObjectProtocol, NSString};
    use objc2_user_notifications::{
        UNAuthorizationOptions, UNMutableNotificationContent, UNNotification,
        UNNotificationPresentationOptions, UNNotificationRequest, UNNotificationResponse,
        UNNotificationSound, UNUserNotificationCenter, UNUserNotificationCenterDelegate,
    };

    use crate::application::ports::ApplicationError;

    struct DelegateHolder(Retained<TetelosoNotificationDelegate>);

    // SAFETY: TetelosoNotificationDelegate has no interior mutable state and is only
    // held alive so UNUserNotificationCenter's weak delegate reference stays valid.
    unsafe impl Send for DelegateHolder {}
    unsafe impl Sync for DelegateHolder {}

    static DELEGATE: OnceLock<DelegateHolder> = OnceLock::new();
    static ON_NOTIFICATION_CLICK: OnceLock<Box<dyn Fn() + Send + Sync>> = OnceLock::new();

    define_class!(
        // SAFETY: NSObject has no subclassing requirements and this class implements no Drop.
        #[unsafe(super(NSObject))]
        #[name = "TetelosoUserNotificationDelegate"]
        struct TetelosoNotificationDelegate;

        unsafe impl NSObjectProtocol for TetelosoNotificationDelegate {}

        unsafe impl UNUserNotificationCenterDelegate for TetelosoNotificationDelegate {
            #[unsafe(method(userNotificationCenter:willPresentNotification:withCompletionHandler:))]
            fn will_present_notification(
                &self,
                _center: &UNUserNotificationCenter,
                _notification: &UNNotification,
                completion_handler: &block2::DynBlock<dyn Fn(UNNotificationPresentationOptions)>,
            ) {
                let options = UNNotificationPresentationOptions::Banner
                    | UNNotificationPresentationOptions::List
                    | UNNotificationPresentationOptions::Sound;
                completion_handler.call((options,));
            }

            #[unsafe(method(userNotificationCenter:didReceiveNotificationResponse:withCompletionHandler:))]
            fn did_receive_notification_response(
                &self,
                _center: &UNUserNotificationCenter,
                _response: &UNNotificationResponse,
                completion_handler: &block2::DynBlock<dyn Fn()>,
            ) {
                if let Some(callback) = ON_NOTIFICATION_CLICK.get() {
                    callback();
                }
                completion_handler.call(());
            }
        }
    );

    impl TetelosoNotificationDelegate {
        fn new() -> Retained<Self> {
            // SAFETY: `TetelosoNotificationDelegate` inherits directly from `NSObject` with no ivars.
            unsafe { msg_send![Self::alloc(), init] }
        }
    }

    pub(super) fn is_running_in_app_bundle() -> bool {
        let Ok(exe) = env::current_exe() else {
            return false;
        };
        if !path_is_macos_app_bundle_exe(&exe) {
            return false;
        }
        NSBundle::mainBundle().bundleIdentifier().is_some()
    }

    fn path_is_macos_app_bundle_exe(exe: &Path) -> bool {
        let Some(macos_dir) = exe.parent() else {
            return false;
        };
        if macos_dir.file_name().and_then(|name| name.to_str()) != Some("MacOS") {
            return false;
        }
        let Some(contents_dir) = macos_dir.parent() else {
            return false;
        };
        if contents_dir.file_name().and_then(|name| name.to_str()) != Some("Contents") {
            return false;
        }
        let Some(bundle_dir) = contents_dir.parent() else {
            return false;
        };
        bundle_dir.extension().and_then(|ext| ext.to_str()) == Some("app")
            && contents_dir.join("Info.plist").is_file()
    }

    fn ensure_delegate_registered(center: &UNUserNotificationCenter) {
        let holder = DELEGATE.get_or_init(|| DelegateHolder(TetelosoNotificationDelegate::new()));
        let protocol: &ProtocolObject<dyn UNUserNotificationCenterDelegate> =
            ProtocolObject::from_ref(&*holder.0);
        center.setDelegate(Some(protocol));
    }

    pub(super) fn init<F: Fn() + Send + Sync + 'static>(on_click: F) {
        if !is_running_in_app_bundle() {
            return;
        }
        let _ = ON_NOTIFICATION_CLICK.set(Box::new(on_click));
        let center = UNUserNotificationCenter::currentNotificationCenter();
        ensure_delegate_registered(&center);

        let options = UNAuthorizationOptions::Alert
            | UNAuthorizationOptions::Sound
            | UNAuthorizationOptions::Badge;
        let block = RcBlock::new(|_granted: Bool, error: *mut NSError| {
            if !error.is_null() {
                // SAFETY: `error` was verified non-null and is valid for the duration of the completion handler.
                let description = unsafe { (&*error).localizedDescription().to_string() };
                eprintln!("macOS notification authorization request failed: {description}");
            }
        });
        center.requestAuthorizationWithOptions_completionHandler(options, &block);
    }

    pub(super) fn send_bundle_notification(
        title: &str,
        body: &str,
    ) -> Result<bool, ApplicationError> {
        if !is_running_in_app_bundle() {
            return Ok(false);
        }

        let center = UNUserNotificationCenter::currentNotificationCenter();
        ensure_delegate_registered(&center);

        let (auth_tx, auth_rx) = mpsc::channel::<Result<bool, String>>();
        let auth_tx = Mutex::new(Some(auth_tx));
        let auth_block = RcBlock::new(move |granted: Bool, error: *mut NSError| {
            let outcome = if !error.is_null() {
                // SAFETY: `error` was verified non-null and is valid for the duration of the completion handler.
                let description = unsafe { (&*error).localizedDescription().to_string() };
                Err(description)
            } else {
                Ok(granted.as_bool())
            };
            if let Ok(mut sender) = auth_tx.lock() {
                if let Some(tx) = sender.take() {
                    let _ = tx.send(outcome);
                }
            }
        });
        let options = UNAuthorizationOptions::Alert
            | UNAuthorizationOptions::Sound
            | UNAuthorizationOptions::Badge;
        center.requestAuthorizationWithOptions_completionHandler(options, &auth_block);

        let granted = match auth_rx.recv_timeout(Duration::from_secs(30)) {
            Ok(Ok(value)) => value,
            Ok(Err(error)) => {
                eprintln!(
                    "macOS UNUserNotificationCenter authorization failed ({error}); falling back to legacy notifier"
                );
                return Ok(false);
            }
            Err(_) => {
                eprintln!(
                    "macOS UNUserNotificationCenter authorization timed out; falling back to legacy notifier"
                );
                return Ok(false);
            }
        };

        if !granted {
            return Err(ApplicationError::Repository(
                "Notificações desativadas no macOS. Ative o teteloso em Ajustes do Sistema > Notificações."
                    .into(),
            ));
        }

        let content = UNMutableNotificationContent::new();
        content.setTitle(&NSString::from_str(title));
        content.setBody(&NSString::from_str(body));
        let default_sound = UNNotificationSound::defaultSound();
        content.setSound(Some(&default_sound));

        let identifier = NSString::from_str(&uuid::Uuid::new_v4().to_string());
        let request = UNNotificationRequest::requestWithIdentifier_content_trigger(
            &identifier,
            &content,
            None,
        );

        let (add_tx, add_rx) = mpsc::channel::<Result<(), String>>();
        let add_tx = Mutex::new(Some(add_tx));
        let add_block = RcBlock::new(move |error: *mut NSError| {
            let outcome = if !error.is_null() {
                // SAFETY: `error` was verified non-null and is valid for the duration of the completion handler.
                let description = unsafe { (&*error).localizedDescription().to_string() };
                Err(description)
            } else {
                Ok(())
            };
            if let Ok(mut sender) = add_tx.lock() {
                if let Some(tx) = sender.take() {
                    let _ = tx.send(outcome);
                }
            }
        });
        center.addNotificationRequest_withCompletionHandler(&request, Some(&add_block));

        match add_rx.recv_timeout(Duration::from_secs(5)) {
            Ok(Ok(())) => Ok(true),
            Ok(Err(error)) => Err(ApplicationError::Repository(format!(
                "Falha ao entregar notificação nativa no macOS: {error}"
            ))),
            Err(_) => Err(ApplicationError::Repository(
                "Tempo esgotado ao entregar notificação nativa no macOS.".into(),
            )),
        }
    }

    #[cfg(test)]
    mod tests {
        use std::fs;

        use super::{is_running_in_app_bundle, path_is_macos_app_bundle_exe};

        #[test]
        fn detects_macos_app_bundle_structure() {
            let dir = tempfile::tempdir().unwrap();
            let contents = dir.path().join("teteloso.app/Contents");
            let macos = contents.join("MacOS");
            fs::create_dir_all(&macos).unwrap();
            fs::write(contents.join("Info.plist"), b"<plist/>").unwrap();
            let exe = macos.join("teteloso");
            fs::write(&exe, b"bin").unwrap();

            assert!(path_is_macos_app_bundle_exe(&exe));
            assert!(!path_is_macos_app_bundle_exe(
                &dir.path().join("target/debug/teteloso")
            ));
            assert!(!is_running_in_app_bundle());
        }
    }
}
