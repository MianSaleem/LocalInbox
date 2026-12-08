use std::fs;
use std::path::Path;
use tauri::{ AppHandle, Manager, Runtime };

/// Bundle identifier used before the rename to LocalInbox (as "Email Testing App" / "MailLocal").
/// The app data folder is named after the identifier, so changing it starts from an empty folder.
const LEGACY_IDENTIFIER: &str = "com.tecdiary.emailtestingapp";

/// One-time copy of stored emails and attachments from the legacy app data folder.
/// Runs only while the new folder has no `emails` directory; the legacy folder is left in place.
pub fn copy_legacy_data<R: Runtime>(app: &AppHandle<R>) {
  let Ok(new_dir) = app.path().app_data_dir() else {
    return;
  };
  let Some(old_dir) = new_dir.parent().map(|p| p.join(LEGACY_IDENTIFIER)) else {
    return;
  };
  if new_dir.join("emails").exists() || !old_dir.join("emails").is_dir() {
    return;
  }

  info!("Copying emails from {} to {}", old_dir.display(), new_dir.display());
  for dir in ["emails", "attachments"] {
    if let Err(e) = copy_dir(&old_dir.join(dir), &new_dir.join(dir)) {
      error!("Failed to copy legacy {}: {}", dir, e);
    }
  }

  // Each saved email stores absolute paths to itself and its attachments: point them at the new folder.
  let (old_prefix, new_prefix) = (old_dir.to_string_lossy().to_string(), new_dir.to_string_lossy().to_string());
  let Ok(entries) = fs::read_dir(new_dir.join("emails")) else {
    return;
  };
  for path in entries.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "eml")) {
    if let Err(e) = rewrite_paths(&path, &old_prefix, &new_prefix) {
      error!("Failed to update paths in {}: {}", path.display(), e);
    }
  }
}

fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
  if !from.is_dir() {
    return Ok(());
  }
  fs::create_dir_all(to)?;
  for entry in fs::read_dir(from)?.flatten() {
    let path = entry.path();
    if path.is_file() {
      fs::copy(&path, to.join(entry.file_name()))?;
    }
  }
  Ok(())
}

fn rewrite_paths(file: &Path, old_prefix: &str, new_prefix: &str) -> Result<(), Box<dyn std::error::Error>> {
  let mut email: serde_json::Value = serde_json::from_str(&fs::read_to_string(file)?)?;
  let fix = |v: &mut serde_json::Value| {
    if let Some(rest) = v.as_str().and_then(|s| s.strip_prefix(old_prefix)) {
      *v = serde_json::Value::String(format!("{}{}", new_prefix, rest));
    }
  };
  if let Some(p) = email.get_mut("path") {
    fix(p);
  }
  if let Some(attachments) = email.get_mut("attachments").and_then(|a| a.as_array_mut()) {
    for a in attachments {
      if let Some(p) = a.get_mut("path") {
        fix(p);
      }
    }
  }
  fs::write(file, serde_json::to_string(&email)?)?;
  Ok(())
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn copies_files_and_rewrites_paths() {
    let base = std::env::temp_dir().join(format!("localinbox-migrate-{}", std::process::id()));
    let (old, new) = (base.join(LEGACY_IDENTIFIER), base.join("top.localinbox.app"));
    fs::create_dir_all(old.join("emails")).unwrap();
    fs::create_dir_all(old.join("attachments")).unwrap();
    let (o, n) = (old.to_string_lossy().to_string(), new.to_string_lossy().to_string());
    let email = serde_json::json!({
      "key": "01ABC", "subject": "Hi",
      "path": format!("{o}/emails/01ABC.eml"),
      "attachments": [{ "name": "a.pdf", "path": format!("{o}/attachments/a.pdf") }]
    });
    fs::write(old.join("emails/01ABC.eml"), email.to_string()).unwrap();
    fs::write(old.join("attachments/a.pdf"), b"pdf").unwrap();

    for dir in ["emails", "attachments"] {
      copy_dir(&old.join(dir), &new.join(dir)).unwrap();
    }
    rewrite_paths(&new.join("emails/01ABC.eml"), &o, &n).unwrap();

    let got: serde_json::Value = serde_json::from_str(&fs::read_to_string(new.join("emails/01ABC.eml")).unwrap()).unwrap();
    assert_eq!(got["path"], format!("{n}/emails/01ABC.eml"));
    assert_eq!(got["attachments"][0]["path"], format!("{n}/attachments/a.pdf"));
    assert_eq!(got["subject"], "Hi");
    assert_eq!(fs::read(new.join("attachments/a.pdf")).unwrap(), b"pdf");
    assert!(old.join("emails/01ABC.eml").exists(), "legacy data is left in place");
    fs::remove_dir_all(&base).unwrap();
  }
}
