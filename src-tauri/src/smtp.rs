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

  add_part(&parsed, &mut payload);
  // Plain text emails are shown in the HTML view too.
  if payload.html.is_empty() {
    payload.html = payload.text.clone();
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

/// Walks the MIME tree at any depth, collecting the text and HTML bodies and the attachments.
fn add_part(part: &ParsedMail, payload: &mut Payload) {
  if part.ctype.mimetype.starts_with("multipart/") {
    for subpart in &part.subparts {
      add_part(subpart, payload);
    }
    return;
  }

  let disposition = part.get_content_disposition();
  let filename = disposition.params.get("filename");
  let is_body = disposition.disposition != DispositionType::Attachment && filename.is_none();

  match part.ctype.mimetype.as_str() {
    "text/plain" if is_body => payload.text.push_str(&decoded(part.get_body())),
    "text/html" if is_body => payload.html.push_str(&decoded(part.get_body())),
    // Everything else, inline images included, is kept as an attachment.
    _ => {
      // The filename is optional; fall back to the Content-Type name, then a generic one.
      let filename = filename
        .or_else(|| part.ctype.params.get("name"))
        .filter(|name| !name.is_empty())
        .cloned()
        .unwrap_or_else(|| format!("attachment-{}", payload.attachments.len() + 1));
      payload.attachments.push((filename, decoded(part.get_body_raw())));
    }
  }
}

/// A part that cannot be decoded is left empty rather than losing the whole email.
fn decoded<T: Default>(body: Result<T, MailParseError>) -> T {
  body.unwrap_or_else(|err| {
    error!("Failed to decode email part: {:?}", err);
    T::default()
  })
}
