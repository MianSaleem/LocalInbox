import { writable } from 'svelte/store';

/**
 * @typedef {Object} ForwardSettings
 * @property {boolean} [enable]
 * @property {boolean} [forward_all]
 * @property {boolean} [different_email]
 * @property {string} [to_email]
 * @property {string} [host]
 * @property {string} [port]
 * @property {string} [username]
 * @property {string} [password]
 */

/**
 * @typedef {Object} AppState
 * @property {boolean} is_win_active
 * @property {boolean} is_mac
 * @property {boolean} is_fullscreen
 * @property {string} [port]
 * @property {string} [ipAddress]
 * @property {string | null} [emailIndex]
 * @property {any} [framework] Selected entry of the Settings framework list.
 * @property {ForwardSettings} [forwardSettings]
 * @property {boolean} [srvStatus]
 * @property {boolean} [setSrvStatus]
 * @property {boolean} [sidebar]
 * @property {boolean} [floatingMenu]
 * @property {boolean} [notifyStatus]
 * @property {boolean} [spamChecking]
 * @property {boolean} [systemNotifications]
 * @property {boolean} [darkMode]
 * @property {boolean} [about]
 */

/**
 * @typedef {Object} EmailLink
 * @property {string} link
 * @property {string} [text]
 * @property {{ ok: boolean, status: number, url: string }} [response]
 */

/**
 * @typedef {Object} Email
 * @property {string} [key]
 * @property {string} [path]
 * @property {boolean} [seen]
 * @property {boolean} [selected]
 * @property {string} [mime]
 * @property {string} [html]
 * @property {string} [text]
 * @property {string} [from]
 * @property {string} [to]
 * @property {string} [subject]
 * @property {string} [date]
 * @property {string} [message_id]
 * @property {string} [x_priority]
 * @property {[string, string][]} [headers]
 * @property {{ name: string, path: string }[]} [attachments]
 * @property {string | number} [spam_score]
 * @property {{ score: string | number, description: string }[]} [spam_rules]
 * @property {EmailLink[]} [links]
 * @property {boolean} [linksChecked]
 */

export const _state = writable(/** @type {AppState} */ ({ is_win_active: true, is_mac: false, is_fullscreen: false }));
export const _email = writable(/** @type {Email} */ ({}));
export const _emails = writable(/** @type {Email[]} */ ([]));
export const _online = writable(false);
