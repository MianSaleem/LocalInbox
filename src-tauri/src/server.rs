use std::str;
use tauri::Emitter;
use std::process::Command;
#[cfg(target_os = "windows")]
use std::net::{ Ipv4Addr, SocketAddrV4, TcpListener };

#[cfg(target_os = "windows")]
fn kill_process_on_port(port: u16) -> Result<(), String> {
  let address = SocketAddrV4::new(Ipv4Addr::new(127, 0, 0, 1), port);
  // Bind to the specified port to get the PID of the process listening on it
  let listener = TcpListener::bind(&address).map_err(|e| e.to_string())?;
  let pid = listener
    .local_addr()
    .map_err(|e| e.to_string())?
    .port() as u32;

  // Use the `taskkill` command to terminate the process
  let output = Command::new("taskkill")
    .args(&["/F", "/PID", &pid.to_string()])
    .output()
    .map_err(|e| e.to_string())?;

  // Check the exit code of the `taskkill` command to see if it succeeded
  if output.status.success() {
    println!("Process listening on port {} has been killed", port);
    Ok(())
  } else {
    Err(format!("Failed to kill process listening on port {}: {}", port, String::from_utf8_lossy(&output.stderr)))
  }
}

#[tauri::command]
pub fn stop_smtp_server(port: u16, window: tauri::Window) {
  #[cfg(unix)]
  stop_smtp_server_unix(port, window);

  #[cfg(target_os = "windows")]
  stop_smtp_server_win(port, window);
}

#[cfg(unix)]
fn stop_smtp_server_unix(port: u16, window: tauri::Window) {
  // let port = 8080;
  // Find the PID of the process listening on the specified port
  let output = Command::new("lsof").arg("-i").arg(format!("tcp:{}", port)).output().expect("Failed to execute command");
  let output_str = str::from_utf8(&output.stdout).unwrap();
  let pid = output_str
    .lines()
    .skip(1)
    .map(|line| line.split_whitespace().nth(1).unwrap().parse::<i32>().unwrap())
    .next()
    .expect("No process found listening on the specified port");

  // Kill the process
  Command::new("kill").arg("-9").arg(pid.to_string()).output().expect("Failed to execute command");
  window.emit("send_notification", "Kill command executed!").unwrap();
}

#[cfg(target_os = "windows")]
fn stop_smtp_server_win(port: u16, window: tauri::Window) {
  // let port = 8080;

  // Kill the process listening on the specified port
  let result = kill_process_on_port(port);
  match result {
    Ok(_) => {
      println!("Process listening on port {} has been killed", port);
      window.emit("send_notification", "Kill command executed!").unwrap();
    }
    Err(error_message) => {
      println!("Failed to kill process listening on port {}: {}", port, error_message);
      window.emit("send_notification", error_message.to_string()).unwrap();
    }
  }
}
