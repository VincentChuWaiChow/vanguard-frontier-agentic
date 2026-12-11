//! The real binary's startup diagnostic when no display server is named (R12.4).
#![cfg(any(target_os = "linux", target_os = "freebsd"))]

use std::{
    io::Read as _,
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

#[test]
fn missing_display_server_is_a_startup_diagnostic_not_a_headless_run() {
    for empty in [false, true] {
        let mut command = Command::new(env!("CARGO_BIN_EXE_vfa-desktop"));
        if empty {
            command.env("WAYLAND_DISPLAY", "").env("DISPLAY", "");
        } else {
            command.env_remove("WAYLAND_DISPLAY").env_remove("DISPLAY");
        }
        let mut child = command
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let deadline = Instant::now() + Duration::from_secs(30);
        let status = loop {
            if let Some(status) = child.try_wait().unwrap() {
                break status;
            }
            if Instant::now() >= deadline {
                child.kill().unwrap();
                child.wait().unwrap();
                panic!("the Desktop kept running headless with no display server (empty: {empty})");
            }
            thread::sleep(Duration::from_millis(20));
        };
        let mut stderr = String::new();
        child
            .stderr
            .take()
            .unwrap()
            .read_to_string(&mut stderr)
            .unwrap();
        assert_eq!(status.code(), Some(1), "{stderr}");
        assert!(
            stderr.contains("neither WAYLAND_DISPLAY nor DISPLAY names a display server"),
            "{stderr}"
        );
    }
}
