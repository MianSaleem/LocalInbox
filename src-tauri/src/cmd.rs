use tauri::Manager;

#[tauri::command]
pub async fn minimize_window(window: tauri::WebviewWindow) {
  window.minimize().unwrap();
}

#[tauri::command]
pub async fn hide_window(window: tauri::WebviewWindow) {
  window.hide().unwrap();
}

#[tauri::command]
pub async fn close_splashscreen(app_handle: tauri::AppHandle) {
  if let Some(splashscreen) = app_handle.get_webview_window("splashscreen") {
    splashscreen.close().unwrap();
  }
  app_handle.get_webview_window("main").unwrap().show().unwrap();
}

#[tauri::command]
pub async fn quit_window(window: tauri::WebviewWindow) {
  window.close().unwrap();
  std::process::exit(0);
}

#[tauri::command]
pub async fn maximize_window(app_handle: tauri::AppHandle) {
  let window = app_handle.get_webview_window("main").unwrap();
  let is_max = window.is_maximized().unwrap();
  if is_max {
    window.unmaximize().unwrap();
  } else {
    window.maximize().unwrap();
  }
}
