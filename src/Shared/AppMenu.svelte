<script>
  // Tauri
  import { exit } from '@tauri-apps/plugin-process';

  import { getVersion } from '@tauri-apps/api/app';
  import { check } from '@tauri-apps/plugin-updater';
  import { relaunch } from '@tauri-apps/plugin-process';
  import { enable, isEnabled, disable } from '@tauri-apps/plugin-autostart';

  import { onMount } from 'svelte';
  import Modal from '@shared/Modal.svelte';
  import { scale } from 'svelte/transition';
  import { shortcut } from '@helpers/shortcut';
  import Confirm from '@shared/Confirm.svelte';
  import { push, router } from 'svelte-spa-router';
  import { notifications } from '@stores/Notifications';
  import { clickOutside } from '@helpers/clickOutside.js';
  import { _state, _emails, _online } from '@stores/AppState';
  import { emptyInbox, openLogs, openNative } from '@helpers/helpers';

  let about = false;
  let version = $state(null);
  let confirm = false;
  let updateData = $state(/** @type {{ current?: string, new?: Record<string, any> }} */ ({}));
  let showMenu = $state(false);
  let auto_start = $state(false);
  let empty_inbox = $state(null);
  let confirmUpdate = $state(false);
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

  // _state.subscribe(s => {
  //   if (s.empty_inbox) {
  //     alert('Empty Inbox');
  //     _state.update(s => ({ ...s, empty_inbox: false }));
  //   }
  // });

  onMount(async () => {
    version = await getVersion();
    auto_start = await isEnabled();
  });

  async function toggleAutoStart() {
    showMenu = false;
    if (await isEnabled()) {
      disable();
      notifications.info('Autostart disabled');
      auto_start = false;
    } else {
      await enable();
      auto_start = true;
      notifications.info('Autostart enabled');
    }
  }

  function goto(page) {
    showMenu = false;
    push(page);
  }

  async function emptyInboxNow() {
    showMenu = false;
    await emptyInbox();
  }

  async function openLogsNow() {
    showMenu = false;
    await openLogs();
  }

  async function showAbout() {
    showMenu = false;
    _state.update(s => ({ ...s, about: true }));
  }

  async function hideAbout() {
    _state.update(s => ({ ...s, about: false }));
  }

  async function checkUpdateNow() {
    showMenu = false;
    if (updateData.new) {
      confirmUpdate = true;
    } else if (updateData.current) {
      notifications.info('You are using the latest version.');
      return true;
    }

    const update = await check();
    if (update) {
      updateData.current = await getVersion();
      updateData.new = { ...update };
      _state.update(s => ({ ...s, confirmUpdate: true }));
    } else {
      notifications.info('You are using the latest version.');
    }

    // const update = await checkUpdate()
    //   .then(res => res)
    //   .catch(error => notifications.error('Error!', error.toString()));
    // if (update && update.shouldUpdate) {
    //   updateData.current = await getVersion();
    //   updateData.new = { ...update.manifest };
    //   confirmUpdate = true;
    // } else if (update) {
    //   notifications.info('You are using the latest version.');
    // }
  }

  async function installUpdateNow() {
    confirmUpdate = false;
    let downloaded = 0;
    let contentLength = 0;
    notifications.info('Downloading the latest version & update will start once download completed.');
    const update = await check();
    await update.downloadAndInstall(event => {
      switch (event.event) {
        case 'Started':
          contentLength = event.data.contentLength;
          console.log(`started downloading ${event.data.contentLength} bytes`);
          break;
        case 'Progress':
          downloaded += event.data.chunkLength;
          console.log(`downloaded ${downloaded} from ${contentLength}`);
          break;
        case 'Finished':
          notifications.info('Download completed & updating now.');
          console.log('download finished');
          break;
      }
    });

    await relaunch();
  }

  async function close() {
    await exit(1);
  }
</script>

<div class="inline-block text-left" use:clickOutside onclick_outside={() => (showMenu = false)}>
  <div class="relative z-50">
    <button
      type="button"
      onclick={() => (showMenu = !showMenu)}
      use:shortcut={{ alt: true, code: 'KeyM' }}
      class="{$_state.is_mac
        ? 'h-8 border-l'
        : 'h-8 border-r'} px-1.5 flex items-center text-black focus:outline-hidden focus:ring-0 select-none bg-white {showMenu
        ? ''
        : 'border-transparent'}"
    >
      <span class="sr-only">App Menu</span>
      <!-- {#if showMenu}
        <svg xmlns="http://www.w3.org/2000/svg" class="h-5 w-5" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
          <path stroke-linecap="round" stroke-linejoin="round" d="M6 18L18 6M6 6l12 12" />
        </svg>
      {:else} -->
      <!-- <svg xmlns="http://www.w3.org/2000/svg" class="h-4 w-4" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
        <path stroke-linecap="round" stroke-linejoin="round" d="M4 6h16M4 12h16M4 18h16" />
      </svg> -->
      <!-- {/if} -->
      <img src="/icon.png" alt="ETA" class="{$_state.is_mac ? 'w-7 h-7' : 'w-7 h-7'} select-none focus:outline-hidden" />
    </button>
  </div>
  {#if showMenu}
    <!-- transition:fly|global={{ y: 20, duration: 200 }} -->
    <div role="presentation" class="w-full fixed top-8 bottom-0 left-0 right-0 transition-opacity z-40" onclick={() => (showMenu = false)}></div>
    <div
      transition:scale|global={{ duration: 200, delay: 0, opacity: 0, start: 0 }}
      class="z-50 absolute top-full mb-4 w-56 bg-white focus:outline-hidden {$_state.is_mac
        ? 'origin-top-right right-0 rounded-bl-lg'
        : 'origin-top-left left-0 rounded-br-lg'}"
    >
      <div
        class="overflow-hidden {$_state.is_mac
          ? 'origin-top-right right-0 left-auto rounded-bl-lg border-b border-l'
          : 'origin-top-left left-0 right-auto rounded-br-lg border-b border-r'}"
      >
        {#each items as item}
          <button
            type="button"
            use:shortcut={item.shortcut}
            onclick={() => goto(item.href)}
            class="w-full text-left flex items-center justify-between px-4 py-1.5 text-sm {router.location == item.href
              ? 'text-gray-900 bg-gray-100 hover:bg-gray-200'
              : 'text-gray-900 hover:bg-gray-200 hover:text-black'}"
          >
            <span class="flex items-center justify-start">
              {@html item.icon}
              {item.name}
            </span>
            <span class="text-[11px] font-mono">{item.key}</span>
          </button>
        {/each}
        <div class="border-t"></div>
        <button
          type="button"
          onclick={() => openLogsNow()}
          use:shortcut={{ alt: true, code: 'KeyL' }}
          class="w-full text-left text-gray-700 flex items-center justify-between px-4 py-1.5 text-sm hover:bg-gray-200 hover:text-black"
        >
          <span class="flex items-center">
            <svg
              xmlns="http://www.w3.org/2000/svg"
              class="h-4 w-4 mr-3"
              fill="none"
              viewBox="0 0 24 24"
              stroke="currentColor"
              stroke-width="2"
            >
              <path
                stroke-linecap="round"
                stroke-linejoin="round"
                d="M5 19a2 2 0 01-2-2V7a2 2 0 012-2h4l2 2h4a2 2 0 012 2v1M5 19h14a2 2 0 002-2v-5a2 2 0 00-2-2H9a2 2 0 00-2 2v5a2 2 0 01-2 2z"
              />
            </svg> Open Logs
          </span>
          <span class="text-[11px] font-mono">Alt+L</span>
        </button>
        <!-- {#if (router.location == '/' || router.location == '/inbox') && $_emails.length} -->
        <Confirm confirmText="Yes, Delete All Emails" cancelText="No">
          {#snippet children(confirmThis)}
            <button
              type="button"
              bind:this={empty_inbox}
              onclick={() => confirmThis(emptyInboxNow)}
              class="w-full text-left text-gray-700 flex items-center px-4 py-1.5 text-sm hover:bg-red-100 hover:text-red-600"
            >
              <svg
                xmlns="http://www.w3.org/2000/svg"
                class="h-4 w-4 mr-3"
                fill="none"
                viewBox="0 0 24 24"
                stroke="currentColor"
                stroke-width="2"
              >
                <path
                  stroke-linecap="round"
                  stroke-linejoin="round"
                  d="M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16"
                />
              </svg> Empty Inbox
            </button>
          {/snippet}
        </Confirm>
        <!-- {/if} -->
        <button
          type="button"
          onclick={() => toggleAutoStart()}
          use:shortcut={{ alt: true, code: 'KeyA' }}
          class="w-full text-left text-gray-700 flex items-center px-4 py-1.5 text-sm hover:bg-gray-200 hover:text-black"
        >
          <span class="flex items-center">
            <svg
              xmlns="http://www.w3.org/2000/svg"
              fill="none"
              viewBox="0 0 24 24"
              stroke-width="2"
              stroke="currentColor"
              class="h-4 w-4 mr-3"
            >
              <path
                stroke-linecap="round"
                stroke-linejoin="round"
                d="M15.59 14.37a6 6 0 0 1-5.84 7.38v-4.8m5.84-2.58a14.98 14.98 0 0 0 6.16-12.12A14.98 14.98 0 0 0 9.631 8.41m5.96 5.96a14.926 14.926 0 0 1-5.841 2.58m-.119-8.54a6 6 0 0 0-7.381 5.84h4.8m2.581-5.84a14.927 14.927 0 0 0-2.58 5.84m2.699 2.7c-.103.021-.207.041-.311.06a15.09 15.09 0 0 1-2.448-2.448 14.9 14.9 0 0 1 .06-.312m-2.24 2.39a4.493 4.493 0 0 0-1.757 4.306 4.493 4.493 0 0 0 4.306-1.758M16.5 9a1.5 1.5 0 1 1-3 0 1.5 1.5 0 0 1 3 0Z"
              />
            </svg>
            {auto_start ? 'Disable' : 'Enable'}
            Auto Start
          </span>
          <!-- <span class="text-[11px] font-mono">Alt+L</span> -->
        </button>
        <button
          type="button"
          onclick={() => checkUpdateNow()}
          class="w-full text-left text-gray-700 flex items-center px-4 py-1.5 text-sm hover:bg-gray-200 hover:text-black"
        >
          <svg
            xmlns="http://www.w3.org/2000/svg"
            class="h-4 w-4 mr-3"
            fill="none"
            viewBox="0 0 24 24"
            stroke="currentColor"
            stroke-width="2"
          >
            <path
              stroke-linecap="round"
              stroke-linejoin="round"
              d="M5 19a2 2 0 01-2-2V7a2 2 0 012-2h4l2 2h4a2 2 0 012 2v1M5 19h14a2 2 0 002-2v-5a2 2 0 00-2-2H9a2 2 0 00-2 2v5a2 2 0 01-2 2z"
            />
          </svg> Check for update
        </button>
        <button
          type="button"
          onclick={() => showAbout()}
          class="w-full text-left text-gray-700 flex items-center px-4 py-1.5 text-sm hover:bg-gray-200 hover:text-black"
        >
          <svg
            xmlns="http://www.w3.org/2000/svg"
            class="h-4 w-4 mr-3"
            fill="none"
            viewBox="0 0 24 24"
            stroke="currentColor"
            stroke-width="2"
          >
            <path stroke-linecap="round" stroke-linejoin="round" d="M13 16h-1v-4h-1m1-4h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z" />
          </svg> About LocalInbox
        </button>
        <div class="border-t"></div>
        <button
          type="button"
          onclick={() => close()}
          use:shortcut={{ alt: true, code: 'F4' }}
          class="w-full text-left text-gray-700 flex items-center justify-between px-4 py-1.5 text-sm hover:bg-gray-200 hover:text-black"
        >
          <span class="flex items-center">
            <svg
              xmlns="http://www.w3.org/2000/svg"
              class="h-4 w-4 mr-3"
              fill="none"
              viewBox="0 0 24 24"
              stroke="currentColor"
              stroke-width="2"
            >
              <path
                stroke-linecap="round"
                stroke-linejoin="round"
                d="M17 16l4-4m0 0l-4-4m4 4H7m6 4v1a3 3 0 01-3 3H6a3 3 0 01-3-3V7a3 3 0 013-3h4a3 3 0 013 3v1"
              />
            </svg> Quit
          </span>
          <span class="text-[11px] font-mono">Alt+F4</span>
        </button>
      </div>
    </div>
  {/if}
</div>

{#if confirmUpdate}
  <Modal onclose={() => (confirmUpdate = false)} maxWidth="max-w-xs" closeable={true} backdrop={true}>
    <div class="-mt-2 mb-4">
      <h4 class="text-lg font-bold mb-2">Update available</h4>
      <p class="text-sm mb-2">
        You are using older version <code class="text-black text-xs font-bold">{updateData.current}</code>, a new version
        <code class="text-black text-xs font-bold">{updateData.new.version}</code> is available.
      </p>
      <p class="text-sm mb-2">Do you want to install update now?</p>
    </div>
    {#snippet footer()}
      <div class="flex flex-row-reverse">
        <button
          type="button"
          onclick={() => installUpdateNow()}
          class="inline-flex justify-center rounded-md border border-transparent shadow-xs print:shadow-none px-4 py-2 bg-blue-600 font-bold text-white hover:bg-blue-700 focus:outline-hidden focus:ring-2 focus:ring-offset-0 focus:ring-blue-300 ml-3 w-auto text-sm"
        >
          Yes, install now
        </button>
        <button
          type="button"
          onclick={() => (confirmUpdate = false)}
          class="inline-flex justify-center rounded-md border border-gray-300 shadow-xs print:shadow-none px-4 py-2 bg-white print:dark:bg-white font-bold text-gray-700 hover:text-gray-500 focus:outline-hidden focus:ring-2 focus:ring-offset-0 focus:ring-blue-300 mt-0 w-auto text-sm"
        >
          No
        </button>
      </div>
    {/snippet}
  </Modal>
{/if}

{#if $_state.about}
  <Modal onclose={() => hideAbout()} maxWidth="max-w-[280px]" closeable={true} backdrop={true}>
    <div class="-mt-2">
      <!-- <h4 class="text-base mb-2 flex items-center">
        <img src="/icon.png" alt="LocalInbox" class="w-7 h-7 -ml-2 mr-2 select-none focus:outline-hidden" />
        LocalInbox
      </h4>
      <div class="border-b -mx-6 px-6"></div> -->
      <div class="text-sm mb-4 text-center">
        <img src="/icon.png" alt="LocalInbox" class="w-20 h-20 mb-1 mx-auto select-none focus:outline-hidden" />
        <!-- <h3 class="text-lg font-bold">LocalInbox</h3> -->
        <button type="button" class="text-lg font-bold" onclick={() => openNative('https://localinbox.top')}>
          LocalInbox
        </button>
        <p>Test every email before it leaves your computer.</p>
      </div>
      <pre class="text-sm text-center"><span class="bg-gray-200 px-4 py-2 rounded-md"
          >Version: <span class="font-bold">{version}</span></span
        ></pre>

      <div class="text-sm mt-6 text-center">
        <p class="text-sm mb-2">By <span class="font-bold">Tecdiary IT Solutions</span></p>
        <button type="button" class="text-sm hover:text-blue-700 cursor-pointer" onclick={() => openNative('https://tecdiary.com')}
          >https://tecdiary.com</button
        >
      </div>
    </div>
  </Modal>
{/if}
