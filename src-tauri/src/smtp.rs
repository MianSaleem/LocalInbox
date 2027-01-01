// use crate::window;
use mailin_embedded::response::OK;
use mailin_embedded::{ Handler, Response, Server, SslConfig };
use mailparse::*;
use os_error::OsError;

use tauri::{Emitter, Window};

// mod killer;
// use killer::{Killer, Unix, Win};

#[derive(Clone, serde::Serialize, Debug)]
struct Payload {
  mime: String,
  headers: Vec<(String, String)>,
  attachments: Vec<(String, std::vec::Vec<u8>)>,
  text: String,
  html: String,
  from: String,
  to: String,
  message_id: String,
  date: String,
  subject: String,
  x_priority: String,
}

#[derive(Clone, Debug)]
struct MyHandler {
  mime: Vec<u8>,
  window: Window,
}

impl MyHandler {
  pub fn new(window: Window) -> MyHandler {
    MyHandler { mime: vec![], window }
  }
}

impl Handler for MyHandler {
  fn data_start(&mut self, _domain: &str, _from: &str, _is8bit: bool, _to: &[String]) -> Response {
    // Reset the buffer at the start of every message so that emails sent over a
    // reused/pooled SMTP connection are not concatenated with the previous ones.
    self.mime.clear();
    OK
  }

  fn data(&mut self, buf: &[u8]) -> std::io::Result<()> {
    self.mime.extend_from_slice(buf);
    Ok(())
  }

  fn data_end(&mut self) -> Response {
    self::parse(&self.mime, self.window.clone());
    // Clear so a subsequent message on the same connection starts fresh.
    self.mime.clear();
    OK
  }
}

#[tauri::command]
pub async fn start_smtp_server(address: Option<String>, window: tauri::Window) -> Option<String> {
  let window = window.clone();
  // println!("address {:?}", address);
  let address = address.unwrap_or_else(|| "127.0.0.1:2525".into());
  let handler = MyHandler::new(window.clone());
  let mut server = Server::new(handler);
  server.with_name("localhost").with_ssl(SslConfig::None).unwrap().with_addr(&address).unwrap();
  let stat = server.serve();

  match stat {
    Ok(_) => {
      window.emit("send_notification", "SMTP server started!").unwrap();
    }
    Err(err) => {
      let error = format!("{:?}", err);
      error!("Failed to start SMTP Server with error: {:?}", OsError::last_os_error().to_string());
      window
        .emit("send_notification", format!("Failed to start SMTP Server with error: {:?}", OsError::last_os_error().to_string()))
        .unwrap();
      // let res = Notification::new("Message")
      //   .title("SMTP Server Failed!")
      //   .body(OsError::last_os_error().to_string())
      //   .show();
      // match res {
      //   Err(er) => error!("notification failed {:?}", er),
      //   Ok(_) => {}
      // }
      // let win = window::main_window(None);
      // let _ = win.emit("server_failed", OsError::last_os_error().to_string());
      return error.into();
    }
  }
  None
}

pub fn parse(mime: &[u8], window: Window) {
  let mut payload = Payload {
    mime: String::from_utf8_lossy(mime).into_owned(),
    headers: vec![],
    attachments: vec![],
    subject: "".to_string(),
    from: "".to_string(),
    to: "".to_string(),
    message_id: "".to_string(),
    date: "".to_string(),
    x_priority: "".to_string(),
    text: "".to_string(),
    html: "".to_string(),
  };

  let parsed = parse_mail(mime).unwrap();
  // println!("parsed: {:?}", parsed);
  for header in parsed.headers.iter() {
    payload.headers.push((header.get_key(), header.get_value()));
    match header.get_key().as_str() {
      "Subject" => {
        payload.subject = header.get_value();
      }
      "From" => {
        payload.from = header.get_value();
      }
      "To" => {
        payload.to = header.get_value();
      }
      "Message-ID" => {
        payload.message_id = header.get_value();
      }
      "Date" => {
        payload.date = header.get_value();
      }
      "X-Priority" => {
        payload.x_priority = header.get_value();
      }
      _ => {}
    }
  }

  let mut add_body_part = |x: ParsedMail| {
    if x.get_content_disposition().disposition == DispositionType::Attachment {
      // The filename is optional; fall back to the Content-Type name, then a generic one.
      let filename = x
        .get_content_disposition()
        .params
        .get("filename")
        .or_else(|| x.ctype.params.get("name"))
        .filter(|name| !name.is_empty())
        .cloned()
        .unwrap_or_else(|| format!("attachment-{}", payload.attachments.len() + 1));
      // println!("filepath: {:?}", &filename);
      let file_data = x.get_body_raw().unwrap();
      payload.attachments.push((filename, file_data));
    } else {
      if x.ctype.mimetype == "text/plain" {
        payload.text = x.get_body().unwrap();
      } else if x.ctype.mimetype == "text/html" {
        payload.html = x.get_body().unwrap();
      }
      payload.html = x.get_body().unwrap();
    }
  };

  if parsed.subparts.is_empty() {
    add_body_part(parsed);
  } else {
    for subpart in parsed.subparts.into_iter() {
      if subpart.subparts.is_empty() {
        add_body_part(subpart);
      } else {
        for subpart in subpart.subparts.into_iter() {
          add_body_part(subpart);
        }
      }
    }
  }

  // let res = Notification::new("Message")
  //   .icon("icons/icon.png")
  //   .title("Email Received!")
  //   .body(&payload.subject)
  //   .show();
  // match res {
  //   Err(ne) => error!("notification failed {:?}", ne),
  //   Ok(_) => {}
  // }

  let _ = window.emit("mail-received", payload);
}
