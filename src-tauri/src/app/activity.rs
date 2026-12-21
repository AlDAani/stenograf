//! Keeps the OS from throttling or sleeping while the queue works.
//!
//! macOS: a `UserInitiated` `NSProcessInfo` activity turns off App Nap (which
//! halves transcription speed in a hidden window) and idle sleep. Windows:
//! `SetThreadExecutionState` on a dedicated thread. Elsewhere a no-op.

use parking_lot::Mutex;

static CURRENT: Mutex<Option<imp::Activity>> = Mutex::new(None);

/// Idempotent.
pub fn set_busy(busy: bool) {
    let mut current = CURRENT.lock();
    match (busy, current.is_some()) {
        (true, false) => *current = imp::begin(),
        (false, true) => {
            if let Some(activity) = current.take() {
                imp::end(activity);
            }
        }
        _ => {}
    }
}

#[cfg(target_os = "macos")]
mod imp {
    use objc2::rc::Retained;
    use objc2::runtime::{NSObjectProtocol, ProtocolObject};
    use objc2_foundation::{NSActivityOptions, NSProcessInfo, NSString};

    pub struct Activity(Retained<ProtocolObject<dyn NSObjectProtocol>>);

    // The token is an opaque immutable object; NSProcessInfo's begin/end
    // activity calls are documented as safe from any thread.
    unsafe impl Send for Activity {}

    pub fn begin() -> Option<Activity> {
        let reason = NSString::from_str("Stenograf is transcribing a queue");
        let token = NSProcessInfo::processInfo()
            .beginActivityWithOptions_reason(NSActivityOptions::UserInitiated, &reason);
        Some(Activity(token))
    }

    pub fn end(activity: Activity) {
        // SAFETY: the token came from beginActivityWithOptions_reason and is ended once.
        unsafe { NSProcessInfo::processInfo().endActivity(&activity.0) }
    }
}

#[cfg(windows)]
mod imp {
    use std::sync::mpsc::{channel, Sender};
    use windows_sys::Win32::System::Power::{
        SetThreadExecutionState, ES_CONTINUOUS, ES_SYSTEM_REQUIRED,
    };

    /// Execution state is per thread, so a thread holds it until told to stop.
    pub struct Activity(Sender<()>);

    pub fn begin() -> Option<Activity> {
        let (tx, rx) = channel::<()>();
        std::thread::Builder::new()
            .name("stenograf-awake".into())
            .spawn(move || {
                // SAFETY: plain Win32 call with flag constants.
                unsafe { SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED) };
                let _ = rx.recv();
                unsafe { SetThreadExecutionState(ES_CONTINUOUS) };
            })
            .ok()?;
        Some(Activity(tx))
    }

    pub fn end(activity: Activity) {
        let _ = activity.0.send(());
    }
}

#[cfg(not(any(target_os = "macos", windows)))]
mod imp {
    pub struct Activity;
    pub fn begin() -> Option<Activity> {
        None
    }
    pub fn end(_: Activity) {}
}
