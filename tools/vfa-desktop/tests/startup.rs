//! The real binary's startup diagnostic when it cannot show a window (R12.4): on Linux and
//! FreeBSD no display server is named, on Windows the window station is not interactive.
#![cfg(any(target_os = "linux", target_os = "freebsd", windows))]

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
use std::{
    io::Read as _,
    process::{Command, Stdio},
};
use std::{
    thread,
    time::{Duration, Instant},
};

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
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

/// The one test of this target on Windows: making the desktop switches this process's station.
/// It shows no window: the only child runs on a station that cannot show one. A control, the
/// same launch on this process's own desktop, opened a window and reported nothing when it was
/// run during development; it is not part of this test, because that window is a real one
/// and can take the focus.
#[cfg(windows)]
#[test]
fn non_interactive_window_station_is_a_startup_diagnostic_not_a_headless_run() {
    use station::{Started, Station};
    use std::io::Write as _;

    const DEADLINE: Duration = Duration::from_secs(30);
    const FAILURE: &str = "Cannot open the native desktop window";
    const GUIDANCE: &str =
        "The Desktop needs an interactive Windows desktop session with a working display.";

    let directory = tempfile::tempdir().unwrap();
    let interactive = station::is_interactive();
    // Before the station is made: it ties this thread to its own desktop, where it looks for
    // windows.
    station::has_visible_window(0);
    let station = match Station::create() {
        Ok(station) => station,
        Err(error) => {
            // libtest has no skipped status and hides `eprintln!` of a passing test: this
            // line on the process's real stderr is the only signal that nothing was checked.
            let mut stderr = std::io::stderr().lock();
            writeln!(
                stderr,
                "SKIP non_interactive_window_station_is_a_startup_diagnostic_not_a_headless_run: \
                 no non-interactive window station for this user ({error}); nothing was checked"
            )
            .unwrap();
            return;
        }
    };
    assert_eq!(
        station::is_interactive(),
        interactive,
        "station not restored"
    );
    let started = Instant::now();
    let mut child = Started::spawn(
        env!("CARGO_BIN_EXE_vfa-desktop"),
        directory.path(),
        station.desktop_name(),
    );
    let code = loop {
        if let Some(code) = child.exit_code() {
            break code;
        }
        assert!(
            !station::has_visible_window(child.id()),
            "the child opened a window on this desktop, so it is not on the new station"
        );
        if started.elapsed() >= DEADLINE {
            let stderr = child.stop();
            panic!("the Desktop kept running with no interactive window station: {stderr}");
        }
        thread::sleep(Duration::from_millis(20));
    };
    let elapsed = started.elapsed();
    let stderr = child.stop();
    println!("non-interactive station: exit code {code} after {elapsed:?}, stderr: {stderr:?}");
    assert_eq!(code, 1, "{stderr}");
    assert!(stderr.contains(FAILURE), "{stderr}");
    assert!(stderr.contains(GUIDANCE), "{stderr}");
}

/// An unnamed window station with one desktop, and a process started on it. Only `WinSta0` is
/// interactive, so a process on the new station cannot show a window. No administrator rights
/// and no desktop switch.
#[cfg(windows)]
mod station {
    use std::{
        ffi::c_void,
        io::{self, PipeReader, Read as _},
        os::windows::{
            ffi::OsStrExt as _,
            io::{AsRawHandle as _, FromRawHandle as _, OwnedHandle},
        },
        path::Path,
        ptr::{null, null_mut},
    };

    type Handle = *mut c_void;

    const UOI_FLAGS: i32 = 1;
    const UOI_NAME: i32 = 2;
    const WSF_VISIBLE: u32 = 1;
    const MAXIMUM_ALLOWED: u32 = 0x0200_0000;
    const HANDLE_FLAG_INHERIT: u32 = 1;
    const STARTF_USESTDHANDLES: u32 = 0x100;
    const WAIT_OBJECT_0: u32 = 0;
    const WAIT_TIMEOUT: u32 = 258;

    #[repr(C)]
    #[derive(Default)]
    struct UserObjectFlags {
        inherit: i32,
        reserved: i32,
        flags: u32,
    }

    #[repr(C)]
    struct StartupInfo {
        size: u32,
        reserved: *mut u16,
        desktop: *mut u16,
        title: *mut u16,
        position_and_fill: [u32; 7],
        flags: u32,
        show_window: u16,
        reserved_size: u16,
        reserved_bytes: *mut u8,
        stdin: Handle,
        stdout: Handle,
        stderr: Handle,
    }

    #[repr(C)]
    struct ProcessInformation {
        process: Handle,
        thread: Handle,
        process_id: u32,
        thread_id: u32,
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn CreateProcessW(
            application: *const u16,
            command_line: *mut u16,
            process_security: *const c_void,
            thread_security: *const c_void,
            inherit_handles: i32,
            flags: u32,
            environment: *const c_void,
            directory: *const u16,
            startup: *const StartupInfo,
            created: *mut ProcessInformation,
        ) -> i32;
        fn SetHandleInformation(object: Handle, mask: u32, flags: u32) -> i32;
        fn WaitForSingleObject(object: Handle, milliseconds: u32) -> u32;
        fn GetExitCodeProcess(process: Handle, code: *mut u32) -> i32;
        fn TerminateProcess(process: Handle, code: u32) -> i32;
    }
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetProcessWindowStation() -> Handle;
        fn SetProcessWindowStation(station: Handle) -> i32;
        fn CreateWindowStationW(
            name: *const u16,
            flags: u32,
            access: u32,
            security: *const c_void,
        ) -> Handle;
        fn CloseWindowStation(station: Handle) -> i32;
        fn CreateDesktopW(
            name: *const u16,
            device: *const u16,
            mode: *const c_void,
            flags: u32,
            access: u32,
            security: *const c_void,
        ) -> Handle;
        fn CloseDesktop(desktop: Handle) -> i32;
        fn GetUserObjectInformationW(
            object: Handle,
            index: i32,
            info: *mut c_void,
            length: u32,
            needed: *mut u32,
        ) -> i32;
        fn EnumWindows(
            callback: unsafe extern "system" fn(Handle, isize) -> i32,
            parameter: isize,
        ) -> i32;
        fn GetWindowThreadProcessId(window: Handle, process: *mut u32) -> u32;
        fn IsWindowVisible(window: Handle) -> i32;
    }

    /// Whether this process's window station can show windows, as GPUI asks at startup.
    pub fn is_interactive() -> bool {
        let mut flags = UserObjectFlags::default();
        // SAFETY: `flags` is a live USEROBJECTFLAGS of the size passed; the station handle is
        // the process's own and is not closed.
        let read = unsafe {
            GetUserObjectInformationW(
                GetProcessWindowStation(),
                UOI_FLAGS,
                (&raw mut flags).cast(),
                size_of::<UserObjectFlags>() as u32,
                null_mut(),
            )
        };
        assert_ne!(read, 0, "{}", io::Error::last_os_error());
        flags.flags & WSF_VISIBLE != 0
    }

    /// Whether `process` has a visible top-level window on this thread's desktop. Reads only
    /// each window's process ID, and the visibility of that process's own windows.
    pub fn has_visible_window(process: u32) -> bool {
        struct Search {
            process: u32,
            found: bool,
        }
        unsafe extern "system" fn visit(window: Handle, search: isize) -> i32 {
            // SAFETY: `search` is the live `Search` below; EnumWindows calls back synchronously.
            let search = unsafe { &mut *(search as *mut Search) };
            let mut owner = 0;
            // SAFETY: `owner` is live; both calls accept a window that is already gone.
            unsafe {
                GetWindowThreadProcessId(window, &mut owner);
                search.found |= owner == search.process && IsWindowVisible(window) != 0;
            }
            1
        }
        let mut search = Search {
            process,
            found: false,
        };
        // SAFETY: `visit` matches WNDENUMPROC and `search` outlives the synchronous call.
        let listed = unsafe { EnumWindows(visit, &raw mut search as isize) };
        assert_ne!(listed, 0, "{}", io::Error::last_os_error());
        search.found
    }

    /// Puts this process back on the station it came from, also when the code between panics.
    struct Restore(Handle);

    impl Drop for Restore {
        fn drop(&mut self) {
            // SAFETY: the process's original station, which nothing here closes.
            if unsafe { SetProcessWindowStation(self.0) } == 0 {
                eprintln!(
                    "cannot restore the window station: {}",
                    io::Error::last_os_error()
                );
            }
        }
    }

    fn wide(text: impl AsRef<std::ffi::OsStr>) -> Vec<u16> {
        text.as_ref().encode_wide().chain([0]).collect()
    }

    pub struct Station {
        station: Handle,
        desktop: Handle,
        desktop_name: String,
    }

    impl Station {
        pub fn create() -> Result<Self, String> {
            // SAFETY: a null name asks for an unnamed station; the other pointer is optional.
            let station = unsafe { CreateWindowStationW(null(), 0, MAXIMUM_ALLOWED, null()) };
            if station.is_null() {
                let error = io::Error::last_os_error();
                return Err(format!("CreateWindowStationW: {error}"));
            }
            let mut created = Self {
                station,
                desktop: null_mut(),
                desktop_name: String::new(),
            };
            let name = wide("Default");
            // A desktop is made on the process's current station.
            created.desktop = created.enter(|| {
                // SAFETY: `name` is live and null-terminated; the other pointers are optional.
                let desktop = unsafe {
                    CreateDesktopW(name.as_ptr(), null(), null(), 0, MAXIMUM_ALLOWED, null())
                };
                if desktop.is_null() {
                    let error = io::Error::last_os_error();
                    return Err(format!("CreateDesktopW: {error}"));
                }
                Ok(desktop)
            })?;
            let mut name = [0_u16; 256];
            let mut needed = 0;
            // SAFETY: `name` is live and writable for the length passed.
            let read = unsafe {
                GetUserObjectInformationW(
                    station,
                    UOI_NAME,
                    name.as_mut_ptr().cast(),
                    size_of_val(&name) as u32,
                    &mut needed,
                )
            };
            assert_ne!(read, 0, "{}", io::Error::last_os_error());
            let length = name.iter().position(|unit| *unit == 0).unwrap();
            // The system chose the station's name.
            created.desktop_name =
                format!("{}\\Default", String::from_utf16_lossy(&name[..length]));
            Ok(created)
        }

        /// What `STARTUPINFOW.lpDesktop` calls the desktop.
        pub fn desktop_name(&self) -> &str {
            &self.desktop_name
        }

        /// Runs `action` with this process on the station, then restores the original one.
        fn enter<T>(&self, action: impl FnOnce() -> T) -> T {
            // SAFETY: returns the process's own station; that handle must not be closed.
            let original = unsafe { GetProcessWindowStation() };
            assert!(!original.is_null(), "{}", io::Error::last_os_error());
            // SAFETY: `self.station` stays open until `self` is dropped.
            let switched = unsafe { SetProcessWindowStation(self.station) };
            assert_ne!(switched, 0, "{}", io::Error::last_os_error());
            let _restore = Restore(original);
            action()
        }
    }

    impl Drop for Station {
        fn drop(&mut self) {
            // SAFETY: both handles were created here and are closed once; the process is back
            // on its original station and no thread was ever put on the desktop.
            unsafe {
                if !self.desktop.is_null() && CloseDesktop(self.desktop) == 0 {
                    eprintln!("cannot close the desktop: {}", io::Error::last_os_error());
                }
                if CloseWindowStation(self.station) == 0 {
                    eprintln!("cannot close the station: {}", io::Error::last_os_error());
                }
            }
        }
    }

    /// A child this test started, ended when the test returns or panics. A test process that
    /// is itself killed can leave it; on the new station it then fails to open its window and
    /// exits by itself.
    pub struct Started {
        process: OwnedHandle,
        id: u32,
        stderr: PipeReader,
    }

    impl Started {
        /// Starts `program` with stderr piped on `desktop`. `Command` cannot name a desktop,
        /// and its child stays on this process's desktop even while this process is switched
        /// to another station (observed on Windows 11).
        pub fn spawn(program: &str, directory: &Path, desktop: &str) -> Self {
            let (stderr, child_stderr) = io::pipe().unwrap();
            // SAFETY: the write end is live and this process's own.
            let inherited = unsafe {
                SetHandleInformation(
                    child_stderr.as_raw_handle(),
                    HANDLE_FLAG_INHERIT,
                    HANDLE_FLAG_INHERIT,
                )
            };
            assert_ne!(inherited, 0, "{}", io::Error::last_os_error());
            let application = wide(program);
            // A profile of its own, inside the test's directory: the start opens the
            // profile before it knows that no window can open (design D8).
            let mut command_line = wide(format!(
                "\"{program}\" {} \"{}\"",
                vfa_desktop::engine_start::PROFILE_OPTION,
                directory.join("profile").display()
            ));
            let directory = wide(directory);
            let mut desktop = wide(desktop);
            let startup = StartupInfo {
                size: size_of::<StartupInfo>() as u32,
                reserved: null_mut(),
                desktop: desktop.as_mut_ptr(),
                title: null_mut(),
                position_and_fill: [0; 7],
                flags: STARTF_USESTDHANDLES,
                show_window: 0,
                reserved_size: 0,
                reserved_bytes: null_mut(),
                stdin: null_mut(),
                stdout: null_mut(),
                stderr: child_stderr.as_raw_handle(),
            };
            let mut created = ProcessInformation {
                process: null_mut(),
                thread: null_mut(),
                process_id: 0,
                thread_id: 0,
            };
            // SAFETY: every string is live and null-terminated, the command line is writable,
            // and `startup` and `created` have the documented layouts.
            let made = unsafe {
                CreateProcessW(
                    application.as_ptr(),
                    command_line.as_mut_ptr(),
                    null(),
                    null(),
                    1,
                    0,
                    null(),
                    directory.as_ptr(),
                    &startup,
                    &mut created,
                )
            };
            assert_ne!(made, 0, "{}", io::Error::last_os_error());
            // SAFETY: CreateProcessW returned both handles to this caller, which owns them.
            let (process, _thread) = unsafe {
                (
                    OwnedHandle::from_raw_handle(created.process),
                    OwnedHandle::from_raw_handle(created.thread),
                )
            };
            Self {
                process,
                id: created.process_id,
                stderr,
            }
        }

        pub fn id(&self) -> u32 {
            self.id
        }

        /// The exit code, or `None` while the child runs.
        pub fn exit_code(&self) -> Option<u32> {
            // SAFETY: the process handle is live and owned.
            match unsafe { WaitForSingleObject(self.process.as_raw_handle(), 0) } {
                WAIT_OBJECT_0 => {}
                WAIT_TIMEOUT => return None,
                other => panic!("wait: {other:#x}, {}", io::Error::last_os_error()),
            }
            let mut code = 0;
            // SAFETY: as above; `code` is live.
            let read = unsafe { GetExitCodeProcess(self.process.as_raw_handle(), &mut code) };
            assert_ne!(read, 0, "{}", io::Error::last_os_error());
            Some(code)
        }

        fn end(&self) {
            // SAFETY: the process handle is live and owned, so it names only this child; ending
            // a child that already ended fails and changes nothing.
            unsafe {
                TerminateProcess(self.process.as_raw_handle(), 1);
                WaitForSingleObject(self.process.as_raw_handle(), 10_000);
            }
        }

        /// Ends the child if it still runs and returns what it wrote to stderr.
        pub fn stop(&mut self) -> String {
            self.end();
            let mut bytes = Vec::new();
            self.stderr.read_to_end(&mut bytes).unwrap();
            String::from_utf8_lossy(&bytes).into_owned()
        }
    }

    impl Drop for Started {
        fn drop(&mut self) {
            self.end();
        }
    }
}
