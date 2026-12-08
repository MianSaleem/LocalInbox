use tauri::{ Runtime, WebviewWindow };

/// Platform tweaks for the main window that can't be set in `tauri.conf.json`.
/// On macOS the transparent, hidden-title title bar comes from the window's
/// `titleBarStyle: "Overlay"` and `hiddenTitle` config instead.
pub(crate) fn setup_main_window<R: Runtime>(window: &WebviewWindow<R>) {
  #[cfg(target_os = "windows")]
  window.set_decorations(false).unwrap();

  #[cfg(not(target_os = "windows"))]
  let _ = window;
}
