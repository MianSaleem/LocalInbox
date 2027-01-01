<script>
  import { platform } from '@tauri-apps/plugin-os';
  import { exit, relaunch } from '@tauri-apps/plugin-process';
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { getVersion } from '@tauri-apps/api/app';
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import { register } from '@tauri-apps/plugin-global-shortcut';
  import { appDataDir, sep } from '@tauri-apps/api/path';
  import { check } from '@tauri-apps/plugin-updater';
  import { writeFile, mkdir, readDir, readTextFile, BaseDirectory } from '@tauri-apps/plugin-fs';

  const appWindow = getCurrentWindow();

  import { ulid } from 'ulid';
  import { onMount, tick, onDestroy } from 'svelte';
  import Router, { router, push } from 'svelte-spa-router';

  import { routes } from './routes';
  import Modal from '@shared/Modal.svelte';
  import Toast from '@shared/Toast.svelte';
  import AppMenu from '@shared/AppMenu.svelte';
  import Loading from '@shared/Loading.svelte';
  import Sidebar from '@shared/Sidebar.svelte';
  import Menu from '@shared/FloatingMenu.svelte';
  import { shortcut } from '@helpers/shortcut';
  import { notifications } from '@stores/Notifications';
  import { _state, _emails, _online } from '@stores/AppState';
  import { startServices, openNative, saveEmail, openLogs, emptyInbox, sendNotificationNow } from '@helpers/helpers';

  let appDataDirPath;
  let emailsPath;
  let attachmentPath;
  let loading = $state(true);
  let permissionGranted;
  let empty_inbox = $state(false);
  let platformName = null;
  let version = null;
  let updateData = {};
  let confirmUpdate = false;
  let items = [
    {
      name: 'Inbox',
      href: '/inbox',
      key: 'Alt+I',
      shortcut: { alt: true, code: 'KeyI' },
      icon: '<svg xmlns="http://www.w3.org/2000/svg" class="h-4 w-4 mr-3" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2"><path stroke-linecap="round" stroke-linejoin="round" d="M20 13V6a2 2 0 00-2-2H6a2 2 0 00-2 2v7m16 0v5a2 2 0 01-2 2H6a2 2 0 01-2-2v-5m16 0h-2.586a1 1 0 00-.707.293l-2.414 2.414a1 1 0 01-.707.293h-3.172a1 1 0 01-.707-.293l-2.414-2.414A1 1 0 006.586 13H4" /></svg>',
    },
    {
      name: 'Attachments',
      href: '/attachments',
      key: 'Alt+A',
      shortcut: { alt: true, code: 'KeyA' },
      icon: '<svg xmlns="http://www.w3.org/2000/svg" class="h-4 w-4 mr-3" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2"><path stroke-linecap="round" stroke-linejoin="round" d="M15.172 7l-6.586 6.586a2 2 0 102.828 2.828l6.414-6.586a4 4 0 00-5.656-5.656l-6.415 6.585a6 6 0 108.486 8.486L20.5 13" /></svg>',
    },
    {
      name: 'Settings',
      href: '/settings',
      key: 'Alt+S',
      shortcut: { alt: true, code: 'KeyS' },
      icon: '<svg xmlns="http://www.w3.org/2000/svg" class="h-4 w-4 mr-3" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2"><path stroke-linecap="round" stroke-linejoin="round" d="M10.325 4.317c.426-1.756 2.924-1.756 3.35 0a1.724 1.724 0 002.573 1.066c1.543-.94 3.31.826 2.37 2.37a1.724 1.724 0 001.065 2.572c1.756.426 1.756 2.924 0 3.35a1.724 1.724 0 00-1.066 2.573c.94 1.543-.826 3.31-2.37 2.37a1.724 1.724 0 00-2.572 1.065c-.426 1.756-2.924 1.756-3.35 0a1.724 1.724 0 00-2.573-1.066c-1.543.94-3.31-.826-2.37-2.37a1.724 1.724 0 00-1.065-2.572c-1.756-.426-1.756-2.924 0-3.35a1.724 1.724 0 001.066-2.573c-.94-1.543.826-3.31 2.37-2.37.996.608 2.296.07 2.572-1.065z" /><path stroke-linecap="round" stroke-linejoin="round" d="M15 12a3 3 0 11-6 0 3 3 0 016 0z" /></svg>',
    },
  ];

  // let unlisten;
  // onDestroy(unlisten);

  onMount(async () => {
    const start_time = performance.now();
    if (import.meta.env.PROD) {
      document.addEventListener('contextmenu', event => event.preventDefault());
    }
    let online = window.navigator.onLine;
    _online.set(online);
    window.addEventListener('offline', () => {
      _online.set(false);
    });
    window.addEventListener('online', () => {
      _online.set(true);
    });

    // unlisten = await appWindow.listen('focus', event => {
    //   console.log(`state-changed: ${event}`);
    // });

    // Flags are stored as 'true'/'false'; sendNotificationNow() stores '1'.
    const flag = (/** @type {string | null} */ v) => v === 'true' || v === '1';
    let sidebar = localStorage.getItem('sidebar') ?? 'true';
    let port = localStorage.getItem('port') || '2525';
    let emailIndex = localStorage.getItem('emailIndex');
    let floatingMenu = localStorage.getItem('floatingMenu') ?? 'true';
    let spamChecking = localStorage.getItem('spamChecking');
    let ipAddress = localStorage.getItem('ipAddress') || '127.0.0.1';
    let notifyStatus = localStorage.getItem('notifyStatus');
    let systemNotifications = localStorage.getItem('systemNotifications');
    let framework = localStorage.getItem('framework') ? JSON.parse(localStorage.getItem('framework')) : null;
    let forwardSettings = localStorage.getItem('forwardSettings') ? JSON.parse(localStorage.getItem('forwardSettings')) : {};
    _state.update(s => ({
      ...s,
      port,
      ipAddress,
      framework,
      emailIndex,
      forwardSettings,
      srvStatus: true,
      is_win_active: true,
      sidebar: flag(sidebar),
      floatingMenu: flag(floatingMenu),
      notifyStatus: flag(notifyStatus),
      spamChecking: flag(spamChecking),
      systemNotifications: flag(systemNotifications),
    }));

    // let emails = localStorage.getItem('emails');
    // _emails.set(emails ? JSON.parse(emails) : []);

    let s = sep();
    appDataDirPath = await appDataDir();
    emailsPath = appDataDirPath + s + 'emails' + s;
    await mkdir(emailsPath, { recursive: true });
    attachmentPath = appDataDirPath + s + 'attachments' + s;
    await mkdir(attachmentPath, { recursive: true });

    await tick();

    // const emails = await readDir(emailsPath).catch(console.log);
    const emails = await readDir(emailsPath, { baseDir: BaseDirectory.AppLocalData });
    let emls = [];
    for (const entry of emails) {
      if (entry.name.endsWith('.eml')) {
        // `DirEntry` has no `path` in plugin-fs v2, only `name` — build the full path ourselves
        // so it matches the absolute path used when a new mail is written (emailsPath + key + '.eml').
        const path = emailsPath + entry.name;
        const contents = await readTextFile(path, {
          baseDir: BaseDirectory.AppConfig,
        });

        let eml = JSON.parse(contents);
        if (emls.filter(e => e.key != eml.key)) {
          emls = [...emls, { ...eml, path }];
        }
      }
    }
    emls.sort(function (a, b) {
      return new Date(b.date).getTime() - new Date(a.date).getTime();
    });
    _emails.set([...emls]);

    listen('change-page', async res => {
      if (res.payload == 'settings') {
        push('/settings');
      } else if (res.payload == 'check_update') {
        await checkUpdateNow();
      } else if (res.payload == 'empty_inbox') {
        empty_inbox = true;
        // _state.update(s => ({ ...s, empty_inbox: true }));
      } else if (res.payload == 'about') {
        _state.update(s => ({ ...s, about: true }));
      } else if (res.payload == 'attachments') {
        push('/attachments');
      } else if (res.payload == 'logs') {
        await openLogs();
      } else if (res.payload == 'website') {
        openNative('https://localinbox.top');
      } else {
        push('/inbox');
      }
    })
      .then()
      .catch();

    try {
      await register('Alt+Shift+E', () => {
        appWindow
          .isVisible()
          .then(res => {
            if (res) {
              appWindow.hide().then().catch();
            } else {
              appWindow.show().then().catch();
              appWindow.setFocus().then().catch();
            }
          })
          .catch();
      })
        .then()
        .catch();
    } catch {}

    // permissionGranted = await isPermissionGranted();
    // if (!permissionGranted) {
    //   const permission = await requestPermission();
    //   permissionGranted = permission === 'granted';
    // }
    // localStorage.setItem('systemNotifications', permissionGranted);
    // _state.update(s => ({ ...s, systemNotifications: permissionGranted }));

    listen('send_notification', async res => {
      // console.log('send_notification', res);
      notifications.info(res.payload);
      // if (!permissionGranted) {
      //   const permission = await requestPermission();
      //   permissionGranted = permission === 'granted';
      // }
      // if (permissionGranted) {
      // sendNotification('Tauri is awesome!');
      sendNotificationNow(res.payload);
      // }
    }).catch();

    listen('server_failed', async res => {
      if ($_state.systemNotifications) {
        sendNotificationNow('SMTP Server Failed!', res.payload);
      }
    }).catch();

    listen('mail-received', async res => {
      let payload = res.payload;
      let key = ulid();
      if (res.payload.attachments && res.payload.attachments.length) {
        let attachments = [];
        for (const [index, [name, bytes]] of res.payload.attachments.entries()) {
          // Prefix with the email key so same-named files from other emails are not overwritten,
          // and strip characters that are not valid in a file name.
          let path = `${attachmentPath}${key}-${index}-${name.replace(/[\\/:*?"<>|\x00-\x1f]/g, '_')}`;
          try {
            // Must be a Uint8Array: a plain array is sent as the text "37,80,68,..."
            await writeFile(path, new Uint8Array(bytes));
            attachments.push({ name, path });
          } catch (error) {
            // Never lose the email because an attachment could not be written.
            console.error('Error writing attachment:', name, error);
            notifications.info(`Failed to save attachment: ${name}`);
          }
        }
        res.payload.attachments = attachments;
      }
      const arr = res.payload.to.match(/^<(.+?)>$/);
      if (arr) {
        res.payload.to = arr[1];
      }
      let file_name = emailsPath + key + '.eml';
      let eml = { ...res.payload, key, seen: false, spam_score: '', spam_rules: [], path: file_name };
      _emails.update(emails => [eml, ...emails]);
      await saveEmail(eml);

      if ($_state.systemNotifications) {
        sendNotificationNow('Email received!', 'Subject: ' + payload.subject);
      }

      if ($_state.forwardSettings?.enable == true && $_state.forwardSettings?.forward_all == true) {
        let mime = payload.mime
          .replace(/^From:(.+?)>/, '')
          .replace(/\sTo:(.+?)\s/, '')
          .replace(/Subject:(.+?)\n/, '')
          .replace(/Date:(.+?)\n/, '');

        invoke('forward_mail', {
          host: $_state.forwardSettings.host,
          port: $_state.forwardSettings.port,
          username: $_state.forwardSettings.username,
          password: $_state.forwardSettings.password,
          emailTo: $_state.forwardSettings.different_email ? $_state.forwardSettings.to_email : payload.to,
          emailSubject: payload.subject + '',
          emailContent: mime + '',
        })
          .then(r => console.log('Forward email res: ', r))
          .catch(e => console.log(e));
      }
    })
      .then(console.log)
      .catch(console.error);

    platformName = await platform();
    let isMac = platformName == 'macos';
    let isFullscreen = await appWindow.isFullscreen();
    _state.update(s => ({ ...s, is_mac: isMac, is_fullscreen: isFullscreen }));
    const end_time = performance.now();
    if (end_time - start_time > 1500) {
      // console.log('Close splash screen');
      await invoke('close_splashscreen');
    } else {
      setTimeout(async () => {
        // console.log('Close splash screen after 2 seconds');
        await invoke('close_splashscreen');
      }, 2000);
    }
    // console.log(end_time - start_time > 1500);
    // setTimeout(async () => {
    //   await invoke('close_splashscreen');
    // }, 500);
    // await startServices();
    loading = false;
    await startServices()
      .catch(console.log)
      .finally(() => (loading = false));

    appWindow.onResized(async payload => {
      const fullscreen = await appWindow.isFullscreen();
      console.log(fullscreen);
      _state.update(s => ({ ...s, is_fullscreen: fullscreen }));
    });
    appWindow.onFocusChanged(payload => {
      if (payload.event == 'tauri://focus') {
        _state.update(s => ({ ...s, is_win_active: true }));
      } else if (payload.event == 'tauri://blur') {
        _state.update(s => ({ ...s, is_win_active: false }));
      } else {
        _state.update(s => ({ ...s, is_win_active: true }));
      }
    });
  });

  async function checkUpdateNow() {
    if (updateData.new) {
      confirmUpdate = true;
    } else if (updateData.current) {
      notifications.info('You are using the latest version.');
      return true;
    }
    const update = await check()
      .then(res => res)
      .catch(error => notifications.error('Error!', error.toString()));
    if (update && update.available) {
      updateData.current = await getVersion();
      updateData.new = { version: update.version, date: update.date, body: update.body };
      confirmUpdate = true;
    } else if (update) {
      notifications.info('You are using the latest version.');
    }
  }

  async function installUpdateNow() {
    confirmUpdate = false;
    notifications.info('Downloading the latest version & update will start once download completed.');
    const update = await check();
    if (update && update.available) {
      await update.downloadAndInstall();
      await relaunch();
    }
  }

  async function minimize() {
    await appWindow.minimize();
  }
  async function maximize() {
    // await invoke('maximize_window').catch(console.log);
    let is_max = await appWindow.isMaximized();
    if (is_max) {
      await appWindow.unmaximize();
    } else {
      await appWindow.maximize();
    }
  }
  async function close() {
    await appWindow.close();
    await exit(1);
  }
  // function handleKeydown(event) {
  //   console.log(`pressed the ${event.key} key code ${event.code}`, event);
  // }
</script>

<!-- <svelte:window on:keydown={handleKeydown} /> -->

<div>
  <div id="titlebar" class="w-full bg-white select-none fixed top-0 z-50 {$_state.is_win_active ? '' : 'opacity-70'}">
    <div class="flex items-center {$_state.is_mac ? 'justify-between' : ''} bg-white text-gray-900 border-b">
      {#if !$_state.is_mac}
        <AppMenu />
      {/if}
      <div
        data-tauri-drag-region
        style="-webkit-app-region: drag"
        class="{$_state.is_mac
          ? `h-8 justify-start text-center pr-2 transition-all ${$_state.is_fullscreen ? 'pl-2' : 'pl-20'}`
          : 'h-8 px-2'} flex-1 flex items-center cursor-default text-sm font-bold antialiased tracking-wide text-gray-900 grow"
      >
        {#if !loading}
          {#if router.location == '/' || router.location == '/inbox'}
            Inbox ({$_emails.length} {$_emails.length == 1 ? 'Email' : 'Emails'})
          {:else if router.location == '/attachments'}
            Attachments
          {:else if router.location == '/settings'}
            Settings
          {/if}
          •
        {/if}
        LocalInbox
      </div>

      {#if $_state.is_mac}
        <AppMenu />
      {:else}
        <div class="flex items-center">
          <button
            type="button"
            aria-label="Minimize"
            onclick={() => minimize()}
            class="w-12 h-8 flex items-center justify-center text-gray-900 hover:text-black hover:bg-gray-200"
          >
            <svg xmlns="http://www.w3.org/2000/svg" class="h-4 w-4" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
              <path stroke-linecap="round" stroke-linejoin="round" d="M18 12H6" />
            </svg>
          </button>
          <button
            type="button"
            aria-label="Maximize"
            onclick={() => maximize()}
            class="w-12 h-8 flex items-center justify-center text-gray-900 hover:text-black hover:bg-gray-200"
          >
            <svg xmlns="http://www.w3.org/2000/svg" class="h-4 w-4" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
              <path
                stroke-linecap="round"
                stroke-linejoin="round"
                d="M8 16H6a2 2 0 01-2-2V6a2 2 0 012-2h8a2 2 0 012 2v2m-6 12h8a2 2 0 002-2v-8a2 2 0 00-2-2h-8a2 2 0 00-2 2v8a2 2 0 002 2z"
              />
            </svg>
          </button>
          <button type="button" aria-label="Close" onclick={() => close()} class="w-12 h-8 flex items-center justify-center text-gray-900 hover:text-white hover:bg-red-500">
            <svg xmlns="http://www.w3.org/2000/svg" class="h-4 w-4" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
              <path stroke-linecap="round" stroke-linejoin="round" d="M6 18L18 6M6 6l12 12" />
            </svg>
          </button>
        </div>
      {/if}
    </div>
  </div>

  <div class={$_state.is_mac ? 'pt-8' : 'pt-8'}>
    {#if loading}
      <Loading fullscreen={true} />
    {:else}
      <main class="pt-px -mt-px">
        <div
          class="overflow-hidden bg-gray-100 flex flex-col"
          style="{$_state.is_mac ? 'height: calc(100vh - 2rem)' : 'height: calc(100vh - 2rem)'};"
        >
          <div class="min-h-0 flex-1 flex overflow-hidden">
            <Sidebar />
            <main
              class="min-w-0 w-full flex-1 lg:flex overflow-auto"
              style="{$_state.is_mac ? 'height: calc(100vh - 1.75rem)' : 'height: calc(100vh - 2rem)'};"
            >
              <Router {routes} />
              <div class="w-0 h-0">
                {#each items as item}
                  <button type="button" use:shortcut={item.shortcut} onclick={() => push(item.href)} class="text-[0px] w-0 h-0">
                    {item.name}
                  </button>
                {/each}
                <button type="button" use:shortcut={{ alt: true, code: 'KeyL' }} onclick={() => openLogs()} class="text-[0px] w-0 h-0">
                  Open Logs
                </button>
                <button type="button" onclick={() => close()} use:shortcut={{ alt: true, code: 'F4' }} class="text-[0px] w-0 h-0">
                  Open Logs
                </button>
              </div>
            </main>
          </div>
          <Menu />
          <Toast />
        </div>
      </main>
    {/if}
  </div>
</div>

{#if empty_inbox}
  <Modal onclose={() => (empty_inbox = false)} maxWidth="max-w-sm" closeable={false}>
    <div class="flex items-start">
      <div class="shrink-0 flex items-center justify-center rounded-full bg-red-100 mx-0 h-10 w-10">
        <svg
          class="h-6 w-6 text-red-600"
          xmlns="http://www.w3.org/2000/svg"
          fill="none"
          viewBox="0 0 24 24"
          stroke="currentColor"
          aria-hidden="true"
        >
          <path
            stroke-linecap="round"
            stroke-linejoin="round"
            stroke-width="2"
            d="M12 9v2m0 4h.01m-6.938 4h13.856c1.54 0 2.502-1.667 1.732-3L13.732 4c-.77-1.333-2.694-1.333-3.464 0L3.34 16c-.77 1.333.192 3 1.732 3z"
          />
        </svg>
      </div>
      <div class="mt-0 ml-4">
        <h3 class="text-base leading-6 font-bold text-neutral-900" id="modal-title">Are you sure you want to perform this action?</h3>
        <div class="mt-2">
          <p class="text-sm text-neutral-500">This action can not be undone!</p>
        </div>
      </div>
    </div>

    <div class="mt-5 flex flex-row-reverse gap-2">
      <button
        type="button"
        onclick={async () => {
          await emptyInbox();
          empty_inbox = false;
        }}
        class="inline-flex justify-center py-2 px-4 border border-transparent text-sm rounded-md text-white bg-red-600 hover:bg-red-700 focus:outline-hidden focus:ring-2 focus:ring-offset-0 focus:ring-red-300 disabled:opacity-50"
        id="confirm-button"
      >
        Yes, Delete All Emails
      </button>
      <button
        type="button"
        onclick={() => (empty_inbox = false)}
        class="inline-flex justify-center py-2 px-4 border border-transparent text-sm rounded-md text-white bg-neutral-700 hover:bg-neutral-600 focus:outline-hidden focus:ring-2 focus:ring-offset-0 focus:ring-indigo-300 disabled:opacity-50"
      >
        Cancel
      </button>
    </div>
  </Modal>
{/if}
