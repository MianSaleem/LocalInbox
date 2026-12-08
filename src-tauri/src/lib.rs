#![cfg_attr(all(not(debug_assertions), target_os = "windows"), windows_subsystem = "windows")]

mod cmd;
mod smtp;
mod server;
mod forward;
mod window;
mod migrate;

use chrono::Local;
use forward::forward_mail;
use smtp::{ start_smtp_server };
// use server::start_smtp_server;
#[macro_use]
extern crate log;
use tauri::Manager;
use tauri::tray::{ MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent };

// fn log_init(app: tauri::AppHandle) {
//   let mut path = std::path::PathBuf::new();
//   path.push(app.path().app_log_dir().as_deref().unwrap());
//   path.push("Logs");
//   let res = std::fs::create_dir_all(&path);
//   match res {
//     Err(e) => println!("Failed to crate log directory {:?}", e),
//     Ok(_) => {}
//   }

//   let local_time = Local::now();
//   let mut name: String = "localinbox_".to_owned();
//   name.push_str(&local_time.format("%Y_%m_%d").to_string());
//   name.push_str(".log");
//   path.push(name);
//   let file = std::fs::OpenOptions::new().create(true).read(true).write(true).append(true).open(&path);
//   CombinedLogger::init(vec![WriteLogger::new(LevelFilter::Info, Config::default(), file.unwrap())]).unwrap();
// }

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
  let mut builder = tauri::Builder
    ::default()
    .plugin(tauri_plugin_autostart::Builder::new().build())
    .plugin(tauri_plugin_os::init())
    .plugin(tauri_plugin_fs::init())
    // .plugin(tauri_plugin_cli::init())
    .plugin(tauri_plugin_http::init())
    .plugin(tauri_plugin_dialog::init())
    .plugin(tauri_plugin_shell::init())
    .plugin(tauri_plugin_opener::init())
    // .plugin(tauri_plugin_process::init())
    .plugin(tauri_plugin_notification::init())
    .plugin(tauri_plugin_clipboard_manager::init())
    .plugin(tauri_plugin_updater::Builder::new().build())
    .plugin(tauri_plugin_global_shortcut::Builder::default().build())
    .plugin(
      tauri_plugin_log::Builder
        ::new()
        .clear_targets()
        .target(
          tauri_plugin_log::Target::new(tauri_plugin_log::TargetKind::LogDir {
            file_name: Some(Local::now().format("%Y_%m_%d").to_string()),
          })
        )
        .format(|out, message, record| {
          out.finish(format_args!("[{}] [{}] {}", Local::now().format("%H:%M:%S"), record.level(), message))
        })
        .level(log::LevelFilter::Info)
        .rotation_strategy(tauri_plugin_log::RotationStrategy::KeepAll)
        .build()
    );

  #[cfg(desktop)]
  {
    builder = builder.plugin(
      tauri_plugin_single_instance::init(|app, _args, _cwd| {
        let _ = app.get_webview_window("main").expect("no main window").set_focus();
      })
    );
  }

  builder
    .setup(|app| {
      // app.manage(server::WebSocketState::default());
      migrate::copy_legacy_data(app.handle());
      window::setup_main_window(&app.get_webview_window("main").unwrap());

      let _tray = TrayIconBuilder::new().build(app)?;

      #[cfg(debug_assertions)]
      app.get_webview_window("main").unwrap().open_devtools();

      Ok(())
    })
    .on_tray_icon_event(|tray, event| {
      if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
        let app = tray.app_handle();
        let window = app.get_webview_window("main").unwrap();
        let visible = window.is_visible().unwrap();
        if visible {
          window.hide().unwrap();
        } else {
          window.show().unwrap();
          window.set_focus().unwrap();
        }
      }
    })
    .invoke_handler(
      tauri::generate_handler![
        start_smtp_server,
        forward_mail,
        server::stop_smtp_server,
        cmd::minimize_window,
        cmd::maximize_window,
        cmd::hide_window,
        cmd::quit_window,
        cmd::close_splashscreen
      ]
    )
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
}

// fn main() {
//   tauri::Builder
//     ::default()
//     .plugin(tauri_plugin_clipboard_manager::init())
//     .plugin(tauri_plugin_dialog::init())
//     .plugin(tauri_plugin_fs::init())
//     .plugin(tauri_plugin_global_shortcut::Builder::new().build())
//     .plugin(tauri_plugin_http::init())
//     .plugin(tauri_plugin_notification::init())
//     .plugin(tauri_plugin_shell::init())
//     .plugin(tauri_plugin_updater::Builder::new().build())
//     .plugin(
//       tauri_plugin_single_instance::init(|app, _args, _cwd| {
//         let _ = app.get_webview_window("main").map(|window| {
//           let _ = window.show();
//           let _ = window.set_focus();
//         });
//       })
//     )
//     .setup(|app| {
//       log_init(app.handle().clone());

//       // Build menu
//       let inbox = MenuItemBuilder::with_id("inbox", "Inbox").accelerator("Alt+I").build(app)?;
//       let logs = MenuItemBuilder::with_id("logs", "Open Logs").accelerator("Alt+L").build(app)?;
//       let settings = MenuItemBuilder::with_id("settings", "Preferences...").accelerator("CmdOrControl+,").build(app)?;
//       let empty_inbox = MenuItemBuilder::with_id("empty_inbox", "Empty Inbox").build(app)?;
//       let attachments = MenuItemBuilder::with_id("attachments", "Attachments").accelerator("Alt+A").build(app)?;
//       let website = MenuItemBuilder::with_id("website", "Visit localinbox.top").build(app)?;
//       let about = MenuItemBuilder::with_id("about", "About LocalInbox").build(app)?;
//       let check_update = MenuItemBuilder::with_id("check_update", "Check for updates...").build(app)?;

//       let help_menu = SubmenuBuilder::new(app, "Help").item(&website).build()?;

//       let file_menu = SubmenuBuilder::new(app, "File").item(&inbox).item(&attachments).item(&empty_inbox).separator().item(&logs).build()?;

//       let edit_menu = SubmenuBuilder::new(app, "Edit").undo().redo().separator().cut().copy().paste().select_all().build()?;

//       let menu = if cfg!(target_os = "macos") {
//         let app_menu = SubmenuBuilder::new(app, "LocalInbox")
//           .item(&about)
//           .item(&check_update)
//           .separator()
//           .item(&settings)
//           .separator()
//           .services()
//           .separator()
//           .hide()
//           .hide_others()
//           .show_all()
//           .separator()
//           .quit()
//           .build()?;

//         MenuBuilder::new(app).item(&app_menu).item(&file_menu).item(&edit_menu).item(&help_menu).build()?
//       } else {
//         MenuBuilder::new(app).item(&file_menu).item(&edit_menu).item(&help_menu).build()?
//       };

//       app.set_menu(menu)?;

//       // Handle menu events
//       app.on_menu_event(|app, event| {
//         match event.id().as_ref() {
//           "quit" => {
//             std::process::exit(0);
//           }
//           "close" => {
//             if let Some(window) = app.get_webview_window("main") {
//               let _ = window.hide();
//             }
//           }
//           _ => {
//             if let Some(window) = app.get_webview_window("main") {
//               let _ = window.emit("change-page", event.id().as_ref());
//             }
//           }
//         }
//       });

//       // Setup tray icon
//       let tray = TrayIconBuilder::new()
//         .icon(app.default_window_icon().unwrap().clone())
//         .on_tray_icon_event(|tray, event| {
//           if let TrayIconEvent::Click { .. } = event {
//             let app = tray.app_handle();
//             if let Some(window) = app.get_webview_window("main") {
//               if window.is_visible().unwrap_or(false) {
//                 let _ = window.hide();
//               } else {
//                 let _ = window.show();
//                 let _ = window.set_focus();
//               }
//             }
//           }
//         })
//         .build(app)?;

//       let window = window::main_window(app.get_webview_window("main"));

//       #[cfg(debug_assertions)]
//       {
//         if let Some(ref w) = window {
//           w.open_devtools();
//         }
//       }

//       Ok(())
//     })
//     .invoke_handler(
//       tauri::generate_handler![
//         start_smtp_server,
//         forward_mail,
//         server::stop_smtp_server,
//         cmd::minimize_window,
//         cmd::maximize_window,
//         cmd::hide_window,
//         cmd::quit_window,
//         cmd::close_splashscreen
//       ]
//     )
//     .run(tauri::generate_context!())
//     .expect("error while running tauri application");
// }
