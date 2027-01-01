import { get } from 'svelte/store';
import { open } from '@tauri-apps/plugin-shell';
import { openPath } from '@tauri-apps/plugin-opener';
import { invoke } from '@tauri-apps/api/core';
import { appDataDir, appLogDir, sep } from '@tauri-apps/api/path';
import { notifications } from '@stores/Notifications';
import { _state, _email, _emails } from '@stores/AppState';
import { writeTextFile, readDir, remove, BaseDirectory } from '@tauri-apps/plugin-fs';
import { isPermissionGranted, requestPermission, sendNotification } from '@tauri-apps/plugin-notification';

export async function startServices(address) {
  let state = get(_state);
  if (!state.ipAddress || !state.port) {
    _state.update(s => ({ ...s, ipAddress: '127.0.0.1', port: '2525' }));
  }
  state = get(_state);
  address = address || `${state.ipAddress}:${state.port}`;
  await invoke('start_smtp_server', { address: address })
    .then(() => {
      _state.update(s => ({ ...s, setSrvStatus: true }));
    })
    .catch();
}

export async function saveEmail(email) {
  if (email?.path) {
    // _email.set(email);
    let contents = JSON.stringify(email);
    // await writeTextFile({ path: email.path, contents }).catch();
    try {
      await writeTextFile(email.path, contents, { baseDir: BaseDirectory.AppConfig });
      console.log('File successfully written!');
    } catch (error) {
      console.error('Error writing file:', error);
    }
    _emails.update(emails => emails.map(e => (email.key == e.key ? email : e)));
  }
}

export async function removeEmail(key) {
  let emails = get(_emails);
  let email = emails.find(e => e.key == key);
  if (!email) {
    return;
  }
  if (email.attachments && email.attachments.length) {
    for (const a of email.attachments) {
      if (a.path) {
        await remove(a.path).catch(err => console.log('Attachment remove failed:', a.path, err));
      }
    }
  }
  if (email.path) {
    await remove(email.path).catch(err => console.log('Email remove failed:', email.path, err));
  }
  _emails.update(emails => emails.filter(e => key != e.key));
}

export async function openNative(page) {
  await open(page);
}

// The shell plugin's open() only accepts http(s), mailto and tel links, so files need openPath().
export async function openAttachment(path) {
  try {
    await openPath(path);
  } catch (error) {
    console.error('Error opening attachment:', path, error);
    notifications.info(`Failed to open attachment: ${error}`);
  }
}

export async function openLogs() {
  let dataDirPath = await appLogDir().catch(console.log);
  if (dataDirPath) {
    await openPath(dataDirPath);
  }
}

export async function sendNotificationNow(title, body) {
  let permissionGranted = await isPermissionGranted();
  if (!permissionGranted) {
    localStorage.removeItem('systemNotifications');
    _state.update(s => ({ ...s, systemNotifications: false }));
    const permission = await requestPermission();
    permissionGranted = permission === 'granted';
  }
  if (permissionGranted) {
    localStorage.setItem('systemNotifications', '1');
    _state.update(s => ({ ...s, systemNotifications: true }));
    sendNotification({ title, body });
  }
}

export async function emptyInbox() {
  let emails = get(_emails);
  for (const email of emails) {
    await removeEmail(email.key).catch(console.log);
  }

  // Sweep the folders too, so files that never made it into the store (orphaned
  // attachments, mails that failed to parse on load) don't survive an empty inbox.
  let s = sep();
  let appDataDirPath = await appDataDir().catch(console.log);
  if (appDataDirPath) {
    for (const dir of ['emails', 'attachments']) {
      let dirPath = appDataDirPath + s + dir + s;
      let entries = await readDir(dirPath).catch(() => []);
      for (const entry of entries) {
        if (entry.isFile) {
          await remove(dirPath + entry.name).catch(err => console.log('Remove failed:', dirPath + entry.name, err));
        }
      }
    }
  }

  _emails.set([]);
  _email.set({});
  _state.update(st => ({ ...st, emailIndex: null }));
  localStorage.removeItem('emailIndex');

  notifications.success('Emails deleted!', 'All the emails has been deleted.');
}

export function format_number(n, d) {
  return Number(n || 0).toLocaleString('en_US', {
    minimumFractionDigits: d || 0,
    maximumFractionDigits: d || 0,
  });
}

export function format_date(d) {
  if (!d) {
    return '';
  }

  return new Date(d).toLocaleDateString('en_US');
}

export function format_datetime(d) {
  if (!d) {
    return '';
  }

  return new Date(d).toLocaleString('en_US');
}
