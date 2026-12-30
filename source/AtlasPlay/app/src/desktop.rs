//! The native launcher and native preferences share a snapshot of the cabin status.
use std::sync::Mutex;
use westplay_host::Status;
static LAST: Mutex<Option<Status>> = Mutex::new(None);
pub fn remember(status: &Status) {
    *LAST.lock().unwrap_or_else(|e| e.into_inner()) = Some(status.clone());
}
pub fn status() -> Status {
    LAST.lock().unwrap_or_else(|e| e.into_inner()).clone().unwrap_or_default()
}
