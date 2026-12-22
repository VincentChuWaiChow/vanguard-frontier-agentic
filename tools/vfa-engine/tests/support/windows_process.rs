//! Windows observation of a helper's reported descendant: the
//! `output-descendant` helper mode writes `descendant <pid>` on stderr there.
//! Shared by tests/output_budget.rs, tests/lifecycle.rs and the engine
//! runtime's unit tests, so it names no crate path: `text` reads a record.

use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::time::Duration;
use tokio::sync::mpsc::Receiver;
use windows_sys::Win32::Foundation::{FALSE, WAIT_OBJECT_0};
use windows_sys::Win32::System::Threading::{
    OpenProcess, WaitForSingleObject, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE,
};

/// Reads the `descendant <pid>` record (heartbeat dots can only precede it)
/// and opens the descendant while it still holds, so the PID names it; the
/// handle then outlives the process, so no PID reuse aliases it.
pub async fn open_reported_descendant<R>(
    stderr: &mut Receiver<R>,
    text: impl Fn(&R) -> &str,
) -> OwnedHandle {
    let pid = tokio::time::timeout(Duration::from_secs(10), async {
        loop {
            let record = stderr
                .recv()
                .await
                .expect("the helper reports its descendant on stderr");
            if let Some((_, pid)) = text(&record).rsplit_once("descendant ") {
                break pid.trim().parse::<u32>().expect("numeric descendant pid");
            }
        }
    })
    .await
    .expect("the descendant record must actually arrive; no sleep-as-proof");
    // SAFETY: OpenProcess takes only plain values and dereferences no
    // pointer. The result is checked for NULL before ownership is taken, and
    // the OwnedHandle is its sole owner, so it is closed exactly once.
    unsafe {
        let raw = OpenProcess(
            PROCESS_SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION,
            FALSE,
            pid,
        );
        assert!(
            !raw.is_null(),
            "OpenProcess({pid}) failed: {}",
            std::io::Error::last_os_error()
        );
        OwnedHandle::from_raw_handle(raw)
    }
}

/// Whether `process` is observed exited (signalled) within `bound`; a zero
/// bound asks whether it has already exited.
pub fn exited_within(process: &OwnedHandle, bound: Duration) -> bool {
    let millis = u32::try_from(bound.as_millis()).unwrap();
    // SAFETY: `process` is a live owned handle opened with SYNCHRONIZE and
    // borrowed for the whole call, so it cannot close during the wait.
    unsafe { WaitForSingleObject(process.as_raw_handle(), millis) == WAIT_OBJECT_0 }
}
