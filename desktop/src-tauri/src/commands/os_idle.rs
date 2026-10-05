/// Seconds since the last OS-wide user input (keyboard/mouse anywhere on the
/// machine), or `None` on platforms without a supported idle API (Linux
/// Wayland). Callers fall back to in-app activity tracking when `None`.
#[tauri::command]
pub fn get_os_idle_seconds() -> Option<u64> {
    // `user-idle` 0.6.0 double-deallocates an IOKit Mach port on macOS
    // 26.4, which terminates the whole app with EXC_GUARD/INVALID_NAME.
    // Fall back to Buzz's in-app activity clock on macOS until the crate is
    // fixed; the Windows implementation remains safe.
    #[cfg(windows)]
    {
        user_idle::UserIdle::get_time()
            .ok()
            .map(|idle| idle.as_seconds())
    }
    #[cfg(not(windows))]
    {
        None
    }
}
