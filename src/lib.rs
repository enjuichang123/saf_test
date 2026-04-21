use android_activity::{AndroidApp, InputStatus, MainEvent, PollEvent};
use jni::objects::{JClass, JString};
use jni::sys::jstring;
use jni::JNIEnv;
use std::sync::{Arc, Mutex};

// Shared storage so the event loop can read the URI when it arrives
static SAF_URI: Mutex<Option<String>> = Mutex::new(None);

/// Called by Java: MainActivity.nativeOnResult(String uri)
/// JNI name must match: Java_<package>_<class>_<method>
/// package = com.example.saf, class = MainActivity, method = nativeOnResult
#[no_mangle]
pub extern "C" fn Java_com_example_saf_MainActivity_nativeOnResult<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    uri: JString<'local>,
) {
    let uri_str: String = env
        .get_string(&uri)
        .map(|s| s.into())
        .unwrap_or_else(|_| "(invalid utf8)".to_string());

    log::info!("SAF result received: {}", uri_str);

    // Store it so the event loop can pick it up
    if let Ok(mut guard) = SAF_URI.lock() {
        *guard = Some(uri_str);
    }
}

#[no_mangle]
pub extern "C" fn android_main(app: AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default().with_max_level(log::LevelFilter::Info),
    );
    log::info!("android_main started");

    let mut running = true;

    while running {
        // Use Some(timeout) to avoid blocking forever and starving the Android lifecycle.
        // None would block until an event arrives — fine in theory but risky on NativeActivity.
        app.poll_events(Some(std::time::Duration::from_millis(100)), |event| {
            log::info!("EVENT: {:?}", event);
            match event {
                PollEvent::Main(MainEvent::Destroy) => {
                    log::info!("Destroy received, exiting loop");
                    running = false;
                }
                PollEvent::Main(MainEvent::InputAvailable) => {
                    if let Ok(mut iter) = app.input_events_iter() {
                        while iter.next(|input| {
                            log::info!("INPUT EVENT: {:?}", input);
                            InputStatus::Unhandled
                        }) {}
                    }
                }
                _ => {}
            }
        });

        // Check if SAF result arrived via JNI
        if let Ok(mut guard) = SAF_URI.lock() {
            if let Some(uri) = guard.take() {
                log::info!("Processing SAF URI on Rust side: {}", uri);
                // TODO: do something with `uri` here — open file, pass to renderer, etc.
            }
        }
    }

    log::info!("android_main exiting");
}
