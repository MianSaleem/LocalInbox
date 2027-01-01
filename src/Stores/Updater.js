import { get, writable } from 'svelte/store';
import { check } from '@tauri-apps/plugin-updater';
import { relaunch } from '@tauri-apps/plugin-process';

const CHECK_TIMEOUT = 15000;

/**
 * @typedef {Object} UpdaterState
 * @property {'idle' | 'checking' | 'current' | 'available' | 'downloading' | 'installing' | 'ready' | 'error'} status
 * @property {string} [version] Version of the available update.
 * @property {string} [notes] Release notes of the available update.
 * @property {number} downloaded Bytes downloaded so far.
 * @property {number} total Download size in bytes, 0 when the server does not tell.
 * @property {string} [error]
 */

/** @type {import('svelte/store').Writable<UpdaterState>} */
export const _updater = writable({ status: 'idle', downloaded: 0, total: 0 });

/** @type {import('@tauri-apps/plugin-updater').Update | null} */
let update = null;

const set = (/** @type {Partial<UpdaterState>} */ values) => _updater.update(s => ({ ...s, ...values }));

const fail = (/** @type {string} */ message, /** @type {unknown} */ error) => {
  console.error(message, error);
  set({ status: 'error', error: `${message} ${error instanceof Error ? error.message : error}` });
};

export async function checkForUpdate() {
  // Keep an update that was already found, or that is being installed.
  if (!['idle', 'current', 'error'].includes(get(_updater).status)) {
    return;
  }
  set({ status: 'checking', error: undefined });
  try {
    await update?.close().catch(() => {});
    update = await check({ timeout: CHECK_TIMEOUT });
    set(update ? { status: 'available', version: update.version, notes: update.body?.trim() } : { status: 'current' });
  } catch (error) {
    update = null;
    fail('Could not check for updates.', error);
  }
}

export async function installUpdate() {
  if (!update || get(_updater).status !== 'available') {
    return;
  }
  set({ status: 'downloading', downloaded: 0, total: 0 });
  try {
    await update.download(event => {
      if (event.event === 'Started') {
        set({ total: event.data.contentLength ?? 0 });
      } else if (event.event === 'Progress') {
        _updater.update(s => ({ ...s, downloaded: s.downloaded + event.data.chunkLength }));
      }
    });
    set({ status: 'installing' });
    // On Windows this exits the app, and the installer starts the new version.
    await update.install();
    set({ status: 'ready' });
  } catch (error) {
    fail('Could not install the update.', error);
  }
}

export async function restartApp() {
  try {
    await relaunch();
  } catch (error) {
    fail('The update is installed, but the app could not restart. Please reopen it.', error);
  }
}
