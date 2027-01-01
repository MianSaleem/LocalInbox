<script>
  import { open } from '@tauri-apps/plugin-shell';
  import { invoke } from '@tauri-apps/api/core';
  import { fetch } from '@tauri-apps/plugin-http';
  import { openUrl } from '@tauri-apps/plugin-opener';
  import { writeText } from '@tauri-apps/plugin-clipboard-manager';

  import { scale } from 'svelte/transition';
  import Confirm from '@shared/Confirm.svelte';
  import Loading from '@shared/Loading.svelte';
  import { onDestroy, onMount, tick } from 'svelte';
  import { notifications } from '@stores/Notifications';
  import { clickOutside } from '@helpers/clickOutside.js';
  import { _state, _emails, _email, _online } from '@stores/AppState';
  import { openNative, openAttachment, saveEmail, removeEmail } from '@helpers/helpers';

  let tabs = $state([]);
  let mails = [];
  let height = $state(400);
  let tab = $state('HTML');
  let iframe = true;
  let copied = $state(false);
  let loading = $state(true);
  let confirm = true;
  let eloading = $state(true);
  let checking = $state(false);
  let uniqueLinks = [];
  let forwarding = $state(false);
  let showHeader = $state(false);
  let showMobileMenu = $state(false);
  let deleting = $state(false);
  const MIN_LIST_WIDTH = 200;
  // Space always left for the sidebar and the email itself.
  const MIN_READER_WIDTH = 400;
  // null keeps the default responsive width until the user resizes the list.
  let listWidth = $state(Number(localStorage.getItem('listWidth')) || null);
  let resizing = $state(false);
  /** @type {HTMLElement | undefined} */
  let listEl = $state();
  // Keys ticked for bulk delete. Not `email.selected`, which marks opened emails and is saved to disk.
  let checkedKeys = $state([]);
  let checkedEmails = $derived($_emails.filter(e => checkedKeys.includes(e.key)));
  let allChecked = $derived($_emails.length > 0 && checkedEmails.length === $_emails.length);

  $effect(() => {
    if ($_email && $_email.key) {
      let t =
        $_email.html === ''
          ? ['Text', 'Attachments', 'Raw', 'Headers', 'Links']
          : ['HTML', 'Source', 'Text', 'Attachments', 'Raw', 'Headers', 'Links'];
      if ($_state.spamChecking) {
        t = [...t, 'Spam Reports'];
      }
      tabs = t;
    }
  });

  onMount(async () => {
    if ($_state.emailIndex) {
      let m = $_emails.filter(e => e.key == $_state.emailIndex);
      selectMail(m);
    }
    tabs =
      $_email.html === ''
        ? ['Text', 'Attachments', 'Raw', 'Headers', 'Links']
        : ['HTML', 'Source', 'Text', 'Attachments', 'Raw', 'Headers', 'Links'];
    if ($_state.spamChecking) {
      tabs.push('Spam Reports');
    }
    window.addEventListener('resize', setContentSize);
    loading = false;
  });

  onDestroy(() => {
    window.removeEventListener('resize', setContentSize);
  });

  function setContentSize() {
    if ($_state.emailIndex && document.getElementById('emailContent')) {
      height =
        document.body.clientHeight -
        document.getElementById('emailHeader').offsetHeight -
        document.getElementById('emailTabs').offsetHeight -
        ($_state.is_mac ? 32 : 32);
    }
  }

  function toggleHeader() {
    showHeader = !showHeader;
    setTimeout(setContentSize, 300);
  }

  async function copy() {
    let prop = tab == 'Text' ? 'text' : tab == 'Source' ? 'html' : tab == 'Raw' ? 'mime' : null;
    if (prop && $_email[prop]) {
      await writeText($_email[prop]);
      copied = true;
      setTimeout(() => (copied = false), 1000);
    }
  }

  async function forwardEmailNow() {
    forwarding = true;
    let mime = $_email.mime
      .replace(/^From:(.+?)>/, '')
      .replace(/\sTo:(.+?)\s/, '')
      .replace(/Subject:(.+?)\n/, '')
      .replace(/Date:(.+?)\n/, '');

    await invoke('forward_mail', {
      host: $_state.forwardSettings.host,
      port: $_state.forwardSettings.port,
      username: $_state.forwardSettings.username,
      password: $_state.forwardSettings.password,
      emailTo: $_state.forwardSettings.different_email ? $_state.forwardSettings.to_email : $_email.to,
      emailSubject: $_email.subject + '',
      emailContent: mime + '',
    })
      .then(r => {
        console.log('Forward email res: ', r);
        notifications.success('Success!', 'Email is successfully forwarded.');
      })
      .catch(e => {
        console.log(e);
        notifications.error('Failed!', 'Unable not forward email, please chcek logs.');
      })
      .finally(() => (forwarding = false));
  }

  async function changeTab(t) {
    tab = t;
    await tick();
    setContentSize();
    if (tab == 'HTML') {
      emailHtmlView();
    }
  }

  async function setLinks(payload) {
    _email.update(e => ({ ...e, links: payload, linksChecked: true }));
    _emails.update(emails => emails.map(mail => (mail.key === $_email.key ? $_email : mail)));
    await saveEmail($_email);
    // localStorage.setItem('emails', JSON.stringify($_emails));
  }

  async function setLink(payload) {
    let links = $_email?.links.map(l => (l.link == payload.link ? payload : l));
    _email.update(e => ({ ...e, links }));
    // _emails.update(emails => emails.map(mail => (mail.key === $_email.key ? $_email : mail)));
    await saveEmail($_email);
    // localStorage.setItem('emails', JSON.stringify($_emails));
  }

  function checkLinks() {
    checking = true;
    $_email?.links.map(l => {
      fetch(l.link, { method: 'GET' })
        .then(res => {
          l.response = { ok: res.ok, status: res.status, url: res.url };
          setLink(l);
        })
        .catch(err => console.log(err))
        .finally(() => (checking = false));
    });
  }

  async function selectMail(email) {
    if ($_state.emailIndex != email.key) {
      eloading = true;
      localStorage.setItem('emailIndex', email.key);
      _state.update(s => ({ ...s, emailIndex: email.key }));

      _emails.update(emails =>
        emails.filter(e => {
          if ((!$_online || !$_state.spamChecking) && e.key === email.key) {
            email.seen = true;
          }
          email.selected = true;
          return e;
        })
      );
      _email.set(email);

      tab = $_email.html === '' ? 'Text' : 'HTML';
      await tick();
      setContentSize();
      emailHtmlView();
      eloading = false;

      if ($_state.spamChecking && $_email.spam_score === '') {
        let sres = await fetch('https://spamcheck.postmarkapp.com/filter', {
          method: 'POST',
          body: JSON.stringify({ email: $_email.mime.toString(), options: 'long' }),
          headers: { Accept: 'application/json', 'Content-Type': 'application/json' },
        })
          .then(async res => {
            let data = await res.json();

            email.seen = true;
            email.spam_score = data.score;
            email.spam_rules = data.rules;
          })
          .catch(err => console.log(err));
      } else {
        email.seen = true;
      }

      await saveEmail(email);
      await tick();
      setContentSize();
    }
    emailHtmlView();
  }

  async function forwardEmail() {}

  function setListWidth(width) {
    const max = Math.max(MIN_LIST_WIDTH, window.innerWidth - MIN_READER_WIDTH);
    listWidth = Math.round(Math.min(Math.max(width, MIN_LIST_WIDTH), max));
  }

  function saveListWidth() {
    if (listWidth) {
      localStorage.setItem('listWidth', String(listWidth));
    }
  }

  function resetListWidth() {
    listWidth = null;
    localStorage.removeItem('listWidth');
  }

  function startResize(e) {
    if (e.button !== 0) {
      return;
    }
    e.preventDefault();
    // Capture the pointer, otherwise the email preview iframe swallows the move events.
    e.currentTarget.setPointerCapture(e.pointerId);
    resizing = true;
  }

  function resizeList(e) {
    if (resizing) {
      setListWidth(e.clientX - listEl.getBoundingClientRect().left);
    }
  }

  function stopResize() {
    if (resizing) {
      resizing = false;
      saveListWidth();
    }
  }

  function resizeWithKeys(e) {
    const step = e.key === 'ArrowLeft' ? -16 : e.key === 'ArrowRight' ? 16 : 0;
    if (step) {
      e.preventDefault();
      setListWidth(listEl.offsetWidth + step);
      saveListWidth();
    }
  }

  function toggleChecked(key) {
    checkedKeys = checkedKeys.includes(key) ? checkedKeys.filter(k => k !== key) : [...checkedKeys, key];
  }

  function toggleAllChecked() {
    checkedKeys = allChecked ? [] : $_emails.map(e => e.key);
  }

  async function deleteChecked() {
    const keys = checkedEmails.map(e => e.key);
    if (deleting || !keys.length) {
      return;
    }
    deleting = true;
    try {
      if (keys.includes($_state.emailIndex)) {
        _email.set({});
        _state.update(s => ({ ...s, emailIndex: null }));
        localStorage.removeItem('emailIndex');
      }
      for (const key of keys) {
        await removeEmail(key);
      }
      checkedKeys = checkedKeys.filter(k => !keys.includes(k));
      notifications.success('Success!', keys.length === 1 ? 'Email has been deleted.' : `${keys.length} emails have been deleted.`);
    } finally {
      deleting = false;
    }
  }

  async function deleteEmail(index) {
    index = index || $_state.emailIndex;
    let res = await removeEmail(index);

    if ($_email.key == index) {
      _email.set({});
      _state.update(s => ({ ...s, emailIndex: null }));
    }

    // if ($_emails.length) {
    //   let emailIndex = $_emails[0].key;
    //   _state.update(s => ({ ...s, emailIndex }));
    //   _emails.update(emails =>
    //     emails.filter(email => {
    //       if (email.key === emailIndex) {
    //         email.seen = true;
    //       }
    //       return email;
    //     })
    //   );

    //   let email = $_emails.find(m => m.key == emailIndex);
    //   _email.set({ ...email });
    // }
    // localStorage.setItem('emails', JSON.stringify($_emails));
    localStorage.setItem('emailIndex', JSON.stringify($_state.emailIndex));
    notifications.success('Success!', 'Email has been deleted.');
  }

  function mailToBlob(data = '') {
    data = `<html lang="en"><head><base target='_blank' /><style> ::-webkit-scrollbar { width: 8px; height: 8px; } ::-webkit-scrollbar-track { background: rgba(0, 0, 0, 0.1); } ::-webkit-scrollbar-track:hover { background: rgba(0, 0, 0, 0.2); } ::-webkit-scrollbar-thumb { background: #a3a3a3; } ::-webkit-scrollbar-thumb:hover { background: #737373; } </style></head><body><div>${
      data || ''
    }</div></body></html>`;
    const blob = new Blob([data], { type: 'text/html' });
    if (iframe) {
      setTimeout(emailHtmlView, 100);
    }
    return URL.createObjectURL(blob);
  }

  function emailHtmlView() {
    uniqueLinks = [];
    const previewIframe = /** @type {HTMLIFrameElement | null} */ (document.getElementById('previewIframe'));

    // document.addEventListener('contextmenu', event => event.preventDefault());
    if (previewIframe) {
      previewIframe.addEventListener('load', () => {
        // if (import.meta.env.PROD) {
          // Links in the preview call open(...) inline, which resolves to document.open: route it to the system browser.
          /** @type {any} */ (previewIframe.contentWindow.document).open = open;
          // previewIframe.contentWindow.document.openUrl = openUrl;
        // }

        // var link = document.createElement('meta');
        // link.setAttribute('http-equiv', 'Content-Security-Policy');
        // link.content =
        //   "default-src asset: blob: data: filesystem: ws: wss: http: https: tauri: 'unsafe-eval' 'unsafe-inline' img-src: 'self'";
        // previewIframe.contentWindow.document.getElementsByTagName('head')[0].appendChild(link);

        // let imgs = previewIframe.contentWindow.document.getElementsByTagName('img');
        // for (var i = 0; i < imgs.length; i++) {
        //   imgs[i].classList.add('no-mode');
        //   // imgs[i].style.filter = 'none !important';
        //   // console.log(imgs[i]);
        // }

        let links = previewIframe.contentWindow.document.getElementsByTagName('a');
        for (var i = 0; i < links.length; i++) {
          if (!uniqueLinks.find(l => l.link == links[i].href)) {
            uniqueLinks.push({ link: links[i].href });
          }
          links[i].setAttribute('onclick', "open('" + links[i].href + "').then().catch(); return false;");
        }
        if (import.meta.env.PROD) {
          previewIframe.contentDocument.oncontextmenu = function () {
            return false;
          };
        }
        if (!$_email.linksChecked && uniqueLinks.length) {
          setLinks(uniqueLinks);
          checkLinks();
        }
      });
    }
  }
</script>

{#if loading}
  <Loading />
{:else if $_emails.length}
  <div
    class="flex items-stretch justify-start w-full"
    style="{$_state.is_mac ? 'height: calc(100vh - 2rem)' : 'height: calc(100vh - 2rem)'};"
  >
    <section
      aria-labelledby="message-heading"
      class="min-w-0 flex-1 flex flex-col overflow-hidden order-last"
      style="{$_state.is_mac ? 'height: calc(100vh - 2rem)' : 'height: calc(100vh - 2rem)'};"
    >
      {#if $_state.emailIndex && $_email?.subject}
        {#if eloading}
          <Loading />
        {:else}
          <div class="min-h-0 flex-1 relative">
            {#if tab == 'Text' || tab == 'Source' || tab == 'Raw'}
              <div class="absolute top-12 lg:top-24 right-2 m-1 mt-1.5 z-10">
                <button type="button" onclick={() => copy()} class="p-1 bg-neutral-100 rounded-md">
                  {#if copied}
                    <svg
                      class="h-5 w-5"
                      fill="currentColor"
                      viewBox="0 0 17 21"
                      xmlns="http://www.w3.org/2000/svg"
                      style="fill-rule:evenodd;clip-rule:evenodd;stroke-linejoin:round;stroke-miterlimit:2;"
                    >
                      <path
                        d="M4.057,1.678C4.56,0.653 5.608,0 6.75,0L9.75,0C10.893,-0 11.94,0.652 12.444,1.678C12.941,1.72 13.436,1.77 13.93,1.828C15.427,2.001 16.5,3.288 16.5,4.757L16.5,18C16.5,19.646 15.146,21 13.5,21L3,21C1.354,21 0,19.646 0,18L0,4.757C0,3.287 1.073,2.001 2.57,1.827C3.063,1.77 3.559,1.72 4.057,1.677L4.057,1.678ZM12.03,10.131C12.172,9.953 12.25,9.732 12.25,9.504C12.25,8.953 11.797,8.5 11.246,8.5C10.942,8.5 10.653,8.639 10.463,8.877L7.151,13.017L5.937,11.804C5.751,11.631 5.507,11.535 5.253,11.535C4.703,11.535 4.25,11.988 4.25,12.538C4.25,12.792 4.346,13.036 4.519,13.222L6.525,15.228C6.713,15.416 6.969,15.521 7.234,15.521C7.539,15.521 7.828,15.383 8.018,15.145L12.03,10.13L12.03,10.131ZM6.75,1.5C5.927,1.501 5.251,2.177 5.25,3L11.25,3C11.25,2.177 10.573,1.5 9.75,1.5L6.75,1.5Z"
                      />
                    </svg>
                  {:else}
                    <svg
                      class="h-5 w-5"
                      fill="currentColor"
                      viewBox="0 0 17 21"
                      xmlns="http://www.w3.org/2000/svg"
                      style="fill-rule:evenodd;clip-rule:evenodd;stroke-linejoin:round;stroke-miterlimit:2;"
                    >
                      <g transform="matrix(1,0,0,1,-3.75,-1.5)">
                        <path
                          d="M10.5,3C9.677,3.001 9.001,3.677 9,4.5L15,4.5C15,3.677 14.323,3 13.5,3L10.5,3ZM7.807,3.178C8.31,2.153 9.358,1.5 10.5,1.5L13.5,1.5C14.643,1.5 15.69,2.152 16.194,3.178C16.691,3.22 17.186,3.27 17.68,3.328C19.177,3.501 20.25,4.788 20.25,6.257L20.25,19.5C20.25,21.146 18.896,22.5 17.25,22.5L6.75,22.5C5.104,22.5 3.75,21.146 3.75,19.5L3.75,6.257C3.75,4.787 4.823,3.501 6.32,3.327C6.813,3.27 7.309,3.22 7.807,3.177L7.807,3.178Z"
                        />
                      </g>
                    </svg>
                  {/if}
                </button>
              </div>
            {/if}

            <!-- Top row -->
            <div id="emailHeader" class="bg-white px-4 py-3 border-b">
              <div class="flex justify-between items-center w-full">
                <div class="w-0 flex-1">
                  <h1 id="message-heading" class="text-lg text-gray-900 truncate font-bold">
                    {$_email?.subject}
                  </h1>
                  {#if showHeader}
                    <div class="mt-1 flex flex-col gap-2">
                      <div class="flex items-center text-sm text-gray-500">
                        To:
                        {$_email?.to}
                      </div>
                      <div class="flex items-center text-sm text-gray-500">
                        From:
                        {$_email?.from}
                      </div>
                      <div class="flex items-center text-sm text-gray-500">Id: {$_email?.message_id}</div>
                      <div class="flex items-center text-sm text-gray-500">
                        Date: {new Date($_email?.date).toLocaleString()}
                      </div>
                    </div>
                  {/if}
                </div>

                <div class="flex items-center justify-end shrink-0 gap-2">
                  <button
                    type="button"
                    aria-label="Headers"
                    onclick={() => (tab = 'Headers')}
                    class="hidden lg:flex items-center justify-center text-gray-700 rounded-full h-8 w-8 -my-2 text-sm hover:bg-neutral-100 {tab ==
                    'Headers'
                      ? 'bg-neutral-100'
                      : ''}"
                  >
                    <svg
                      xmlns="http://www.w3.org/2000/svg"
                      class="h-5 w-5"
                      fill="none"
                      viewBox="0 0 24 24"
                      stroke="currentColor"
                      stroke-width="2"
                    >
                      <path stroke-linecap="round" stroke-linejoin="round" d="M13 16h-1v-4h-1m1-4h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z" />
                    </svg>
                  </button>
                  <div
                    use:clickOutside
                    onclick_outside={() => (showMobileMenu = false)}
                    class="relative z-10 inline-block lg:hidden text-left"
                  >
                    <div class="relative z-20">
                      <button
                        type="button"
                        onclick={() => (showMobileMenu = !showMobileMenu)}
                        class="flex items-center justify-center text-gray-700 rounded-full h-8 w-8 -my-2 text-sm hover:bg-neutral-100 {showMobileMenu
                          ? 'bg-neutral-100'
                          : ''}"
                      >
                        <span class="sr-only">Open options</span>
                        <svg
                          xmlns="http://www.w3.org/2000/svg"
                          class="h-5 w-5"
                          fill="none"
                          viewBox="0 0 24 24"
                          stroke="currentColor"
                          stroke-width="2"
                        >
                          <path
                            stroke-linecap="round"
                            stroke-linejoin="round"
                            d="M12 5v.01M12 12v.01M12 19v.01M12 6a1 1 0 110-2 1 1 0 010 2zm0 7a1 1 0 110-2 1 1 0 010 2zm0 7a1 1 0 110-2 1 1 0 010 2z"
                          />
                        </svg>
                      </button>
                    </div>

                    {#if showMobileMenu}
                      <div
                        role="presentation"
                        onclick={() => (showMobileMenu = false)}
                        class="w-full h-screen fixed inset-0 transition-opacity z-10"></div>
                      <div
                        transition:scale|global={{ duration: 200, delay: 0, opacity: 0, start: 0 }}
                        class="z-20 origin-top-right absolute right-0 mt-4 w-48 rounded-md shadow-lg bg-white ring-1 ring-black/5 focus:outline-hidden"
                      >
                        <div class="py-1" role="none">
                          {#each tabs as t}
                            <button
                              type="button"
                              onclick={() => {
                                showMobileMenu = false;
                                tab = t;
                              }}
                              class="w-full flex items-center justify-between text-left text-gray-700 hover:bg-neutral-100 px-4 py-2 text-sm {tab ==
                              t
                                ? 'bg-neutral-100'
                                : ''}"
                            >
                              <span>{t}</span>
                              {#if t === 'Spam Reports' && $_email?.spam_score !== ''}
                                <span
                                  class="ml-1 rounded-full text-xs px-3 py-1 -my-1 font-bold {tab === t
                                    ? 'bg-white text-gray-500'
                                    : 'bg-gray-500 text-white'}"
                                >
                                  {$_email?.spam_score}
                                </span>
                              {/if}
                              {#if t === 'Attachments' && $_email?.attachments}
                                <span
                                  class="ml-1 rounded-full text-xs px-3 py-1 -my-1 font-bold {tab === t
                                    ? 'bg-white text-gray-500'
                                    : 'bg-gray-500 text-white'}"
                                >
                                  {$_email?.attachments.length}
                                </span>
                              {/if}
                              {#if t === 'Links' && $_email?.links && $_email?.links.length && $_email?.links.filter(l => l.response && !l.response.ok).length}
                                <span
                                  class="ml-1 rounded-full text-xs px-3 py-1 -my-1 font-bold text-white {$_email?.links.filter(
                                    l => l.response && !l.response.ok
                                  ).length
                                    ? 'bg-red-500'
                                    : 'bg-gray-500'}"
                                >
                                  {$_email?.links.filter(l => l.response && !l.response.ok).length}/{$_email?.links.length}
                                </span>
                              {/if}
                            </button>
                          {/each}
                        </div>
                      </div>
                    {/if}
                  </div>

                  {#if $_state.forwardSettings?.enable == true}
                    <button
                      type="button"
                      disabled={forwarding}
                      onclick={() => forwardEmailNow()}
                      class="flex items-center justify-center text-gray-700 rounded-full h-8 w-8 -my-2 text-sm hover:bg-neutral-100"
                    >
                      {#if forwarding}
                        <Loading imageOnly={true} size="h-5 w-5" />
                      {:else}
                        <svg
                          xmlns="http://www.w3.org/2000/svg"
                          class="h-5 w-5 scale-x-[-1]"
                          fill="none"
                          viewBox="0 0 24 24"
                          stroke="currentColor"
                          stroke-width="2"
                        >
                          <path stroke-linecap="round" stroke-linejoin="round" d="M3 10h10a8 8 0 018 8v2M3 10l6 6m-6-6l6-6" />
                        </svg>
                      {/if}
                    </button>
                  {/if}
                  <Confirm confirmText="Yes, delete" cancelText="No">
                    {#snippet children(confirmThis)}
                    <button
                      type="button"
                      aria-label="Delete email"
                      onclick={() => confirmThis(deleteEmail)}
                      class="flex items-center justify-center text-gray-700 rounded-full h-8 w-8 -my-2 text-sm hover:bg-red-500 hover:text-white"
                    >
                      <svg
                        xmlns="http://www.w3.org/2000/svg"
                        class="h-5 w-5"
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
                      </svg>
                    </button>
                    {/snippet}
                  </Confirm>
                </div>
              </div>
            </div>

            <!-- Tabs row -->
            <div id="emailTabs" class="hidden lg:block border-b px-4 pt-2">
              <nav class="flex pb-2 space-x-1" aria-label="Tabs">
                {#each tabs as t}
                  <button
                    onclick={() => changeTab(t)}
                    class="flex items-center px-2 py-1 text-sm rounded-md cursor-pointer hover:bg-gray-200
                  {t == tab ? 'text-sm bg-gray-200 text-gray-800' : 'text-gray-600 hover:text-gray-800'}
                "
                  >
                    {t}
                    {#if t === 'Spam Reports' && $_email?.spam_score !== ''}
                      <span
                        class="ml-1 rounded-full text-xs px-2 flex justify-center items-center font-bold {tab === t
                          ? 'bg-white text-gray-500'
                          : 'bg-gray-500 text-white'}"
                      >
                        {$_email?.spam_score}
                      </span>
                    {/if}
                    {#if t === 'Attachments' && $_email?.attachments}
                      <span
                        class="ml-1 rounded-full text-xs px-2 flex justify-center items-center font-bold {tab === t
                          ? 'bg-white text-gray-500'
                          : 'bg-gray-500 text-white'}"
                      >
                        {$_email?.attachments.length}
                      </span>
                    {/if}
                    {#if t === 'Links' && $_email?.links && $_email?.links.length && $_email?.links.filter(l => l.response && !l.response.ok).length}
                      <span
                        class="ml-1 rounded-full text-white text-xs px-2 flex justify-center items-center font-bold {$_email?.links.filter(
                          l => l.response && !l.response.ok
                        ).length
                          ? 'bg-red-500'
                          : 'bg-gray-500'}"
                      >
                        {$_email?.links.filter(l => l.response && !l.response.ok).length}/{$_email?.links.length}
                      </span>
                    {/if}
                  </button>
                {/each}
              </nav>
            </div>

            <!-- Contents -->
            <div
              class="scroll"
              id="emailContent"
              style="margin: 0; padding: 0; width: 100%; height: {height}px; min-height: {height}px; overflow-x: hidden; overflow-y: auto;"
            >
              <!-- :class="tab == 'HTML' ? 'overflow-hidden' : 'overflow-x-hidden overflow-y-auto'"
          :style="{ height: height + 'px', width: width + 'px', minWidth: width + 'px', minHeight: height + 'px' }" -->
              <div class="shrink-0 w-full {iframe && tab == 'HTML' ? '' : 'p-4'}">
                {#if tab == 'HTML'}
                  <div class="isolate {iframe && tab == 'HTML' ? '' : 'rounded-lg p-2'}">
                    <!-- :srcdoc="email?.html" -->
                    <iframe
                      title="Email"
                      class="scroll block"
                      scrolling="yes"
                      frameBorder="0"
                      id="previewIframe"
                      src={mailToBlob($_email?.html)}
                      style="margin: 0; padding: 0; width: 100%; height: {height}px; min-height: {height}px; overflow-x: hidden; overflow-y: auto;"></iframe>
                  </div>
                {:else if tab == 'Attachments'}
                  <div class="whitespace-pre-wrap p-2 text-sm font-sans text-gray-600">
                    {#if $_email?.attachments && $_email?.attachments.length}
                      <ul class="bg-white border border-gray-200 rounded-md divide-y divide-gray-200">
                        {#each $_email?.attachments as a}
                          <li class="pl-3 pr-4 py-3 flex items-center justify-between text-sm">
                            <div class="w-0 flex-1 flex items-center">
                              <svg
                                xmlns="http://www.w3.org/2000/svg"
                                class="shrink-0 h-6 w-6 text-gray-400"
                                fill="none"
                                viewBox="0 0 24 24"
                                stroke="currentColor"
                                stroke-width="2"
                              >
                                <path
                                  stroke-linecap="round"
                                  stroke-linejoin="round"
                                  d="M15.172 7l-6.586 6.586a2 2 0 102.828 2.828l6.414-6.586a4 4 0 00-5.656-5.656l-6.415 6.585a6 6 0 108.486 8.486L20.5 13"
                                />
                              </svg>
                              <span class="ml-2 flex-1 w-0 truncate"> {a.name}</span>
                            </div>
                            <div class="ml-4 shrink-0">
                              <button onclick={() => openAttachment(a.path)} class="bold text-indigo-600 hover:text-indigo-500">Open</button>
                            </div>
                          </li>
                        {/each}
                      </ul>
                    {:else}
                      <div class="min-w-0 flex-1 flex flex-col items-center justify-center overflow-hidden">
                        <!-- :style="{ height: height - 90 + 'px' }" -->
                        <svg
                          xmlns="http://www.w3.org/2000/svg"
                          class="mx-auto h-10 w-10 text-gray-400"
                          fill="none"
                          viewBox="0 0 24 24"
                          stroke="currentColor"
                          stroke-width="2"
                        >
                          <path
                            stroke-linecap="round"
                            stroke-linejoin="round"
                            d="M15.172 7l-6.586 6.586a2 2 0 102.828 2.828l6.414-6.586a4 4 0 00-5.656-5.656l-6.415 6.585a6 6 0 108.486 8.486L20.5 13"
                          />
                        </svg>
                        <h3 class="mt-4 font-bold text-gray-500">No email attachment!</h3>
                      </div>
                    {/if}
                  </div>
                {:else if tab == 'Text'}
                  <pre class="whitespace-pre-wrap break-all p-2 text-sm font-sans text-gray-600 relative">{$_email?.text}</pre>
                {:else if tab == 'Source'}
                  <pre class="whitespace-pre-wrap break-all p-2 text-sm font-mono text-gray-600 relative">{$_email?.html}</pre>
                {:else if tab == 'Raw'}
                  <pre class="whitespace-pre-wrap break-all p-2 text-sm font-mono text-gray-600 relative">{$_email?.mime}</pre>
                {:else if tab == 'Headers'}
                  <div class="whitespace-pre-wrap p-2 text-sm font-mono text-gray-600">
                    {#each $_email?.headers as header}
                      <div class="mb-2">
                        <span class="font-bold">{header[0]}</span>
                        <span>: {header[1]}</span>
                      </div>
                    {/each}
                  </div>
                {:else if tab == 'Spam Reports' && $_email && $_email?.spam_score != ''}
                  <div class="whitespace-pre-wrap p-2 text-sm font-sans text-gray-600">
                    <div class="text-sm font-sans text-gray-600">
                      <h1 class=" font-bold text-base mb-2">Your SpamAssassin score is {$_email?.spam_score}!</h1>
                      <p class="mb-4 text-sm text-gray-500">
                        {"The lower your score, the more likely your email is going to be received in your subscribers' inboxes."}
                      </p>
                      <div class="flex flex-col">
                        <div class="-my-4 overflow-x-auto">
                          <div class="py-4 align-middle inline-block min-w-full">
                            <div class="overflow-hidden border border-gray-200 sm:rounded-lg">
                              <table class="min-w-full divide-y divide-gray-200">
                                <thead class="bg-gray-50">
                                  <tr>
                                    <th
                                      scope="col"
                                      class="w-20 px-4 py-3 text-left text-xs font-bold text-gray-500 uppercase tracking-wider"
                                    >
                                      Score
                                    </th>
                                    <th scope="col" class="px-4 py-3 text-left text-xs font-bold text-gray-500 uppercase tracking-wider">
                                      Description
                                    </th>
                                  </tr>
                                </thead>
                                <tbody>
                                  {#each $_email?.spam_rules as rule, index}
                                    <tr class={index % 2 == 0 ? 'bg-gray-50' : 'bg-white'}>
                                      <td class="w-20 px-4 py-3 whitespace-nowrap text-sm font-bold font-mono text-right text-gray-900">
                                        {rule.score}
                                      </td>
                                      <td class="px-4 py-3 whitespace-nowrap text-sm text-gray-500">{rule.description}</td>
                                    </tr>
                                  {/each}
                                </tbody>
                              </table>
                            </div>
                          </div>
                        </div>
                      </div>
                    </div>
                  </div>
                {:else if tab == 'Links'}
                  <div class="whitespace-pre-wrap p-2 text-sm font-sans text-gray-600">
                    {#if $_email?.links && $_email?.links.length}
                      <div class="mb-2 -mt-2 flex items-center justify-between">
                        <span class="font-bold">
                          {$_email?.links.length == 1 ? $_email?.links.length + ' Link' : $_email?.links.length + ' Links'}
                          <span class="text-red-500">
                            ({$_email?.links.filter(l => l.response && !l.response.ok).length} Broken)
                          </span>
                        </span>

                        <button
                          onclick={() => checkLinks()}
                          disabled={checking}
                          class="inline-flex items-center px-2 py-1 text-white focus:outline-hidden focus:ring-2 focus:ring-blue-300 {checking
                            ? 'animate-spin'
                            : ''}"
                        >
                          <svg
                            xmlns="http://www.w3.org/2000/svg"
                            class="shrink-0 h-6 w-6 text-gray-700"
                            fill="none"
                            viewBox="0 0 24 24"
                            stroke="currentColor"
                            stroke-width="2"
                          >
                            <path
                              stroke-linecap="round"
                              stroke-linejoin="round"
                              d="M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15"
                            />
                          </svg>
                          <!-- Check Again -->
                        </button>
                      </div>
                      <ul class="bg-white border border-gray-200 rounded-md divide-y divide-gray-200">
                        {#each $_email?.links as l}
                          <li class="pl-3 pr-4 py-3 flex items-center justify-between text-sm">
                            <div class="w-0 flex-1 flex items-center">
                              {#if !l.response}
                                <svg
                                  xmlns="http://www.w3.org/2000/svg"
                                  class="shrink-0 h-6 w-6 text-yellow-600"
                                  fill="none"
                                  viewBox="0 0 24 24"
                                  stroke="currentColor"
                                  stroke-width="2"
                                >
                                  <path
                                    stroke-linecap="round"
                                    stroke-linejoin="round"
                                    d="M12 8v4m0 4h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z"
                                  />
                                </svg>
                              {:else if l.response?.ok}
                                <svg
                                  xmlns="http://www.w3.org/2000/svg"
                                  class="shrink-0 h-6 w-6 text-green-600"
                                  fill="none"
                                  viewBox="0 0 24 24"
                                  stroke="currentColor"
                                  stroke-width="2"
                                >
                                  <path stroke-linecap="round" stroke-linejoin="round" d="M9 12l2 2 4-4m6 2a9 9 0 11-18 0 9 9 0 0118 0z" />
                                </svg>
                              {:else}
                                <svg
                                  xmlns="http://www.w3.org/2000/svg"
                                  class="shrink-0 h-6 w-6 text-red-500"
                                  fill="none"
                                  viewBox="0 0 24 24"
                                  stroke="currentColor"
                                  stroke-width="2"
                                >
                                  <path
                                    stroke-linecap="round"
                                    stroke-linejoin="round"
                                    d="M10 14l2-2m0 0l2-2m-2 2l-2-2m2 2l2 2m7-2a9 9 0 11-18 0 9 9 0 0118 0z"
                                  />
                                </svg>
                              {/if}
                              {#if l.response}
                                <span class="ml-2"> {l.response.status}</span>
                              {/if}
                              <span class="ml-2 flex-1 w-0 truncate"> {l.link}</span>
                            </div>
                            <div class="ml-4 shrink-0">
                              <button onclick={() => openNative(l.link)} class="bold text-indigo-600 hover:text-indigo-500">Open</button>
                            </div>
                          </li>
                        {/each}
                      </ul>
                    {:else}
                      <div class="min-w-0 flex-1 flex flex-col items-center justify-center overflow-hidden">
                        <!-- :style="{ height: height - 90 + 'px' }" -->
                        <svg
                          xmlns="http://www.w3.org/2000/svg"
                          class="mx-auto h-10 w-10 text-gray-400"
                          fill="none"
                          viewBox="0 0 24 24"
                          stroke="currentColor"
                          stroke-width="2"
                        >
                          <path
                            stroke-linecap="round"
                            stroke-linejoin="round"
                            d="M13.828 10.172a4 4 0 00-5.656 0l-4 4a4 4 0 105.656 5.656l1.102-1.101m-.758-4.899a4 4 0 005.656 0l4-4a4 4 0 00-5.656-5.656l-1.1 1.1"
                          />
                        </svg>
                        <h3 class="mt-4 font-bold text-gray-500">No email links!</h3>
                      </div>
                    {/if}
                  </div>
                {/if}
              </div>
            </div>
          </div>
        {/if}
      {:else}
        <div class="min-w-0 flex-1 h-full flex flex-col items-center justify-center overflow-hidden">
          <svg
            xmlns="http://www.w3.org/2000/svg"
            class="mx-auto h-10 w-10 text-gray-400"
            fill="none"
            viewBox="0 0 24 24"
            stroke="currentColor"
            stroke-width="2"
          >
            <path
              stroke-linecap="round"
              stroke-linejoin="round"
              d="M20 13V6a2 2 0 00-2-2H6a2 2 0 00-2 2v7m16 0v5a2 2 0 01-2 2H6a2 2 0 01-2-2v-5m16 0h-2.586a1 1 0 00-.707.293l-2.414 2.414a1 1 0 01-.707.293h-3.172a1 1 0 01-.707-.293l-2.414-2.414A1 1 0 006.586 13H4"
            />
          </svg>
          <h3 class="mt-4 font-bold text-gray-700">No email selected!</h3>
          <p class="mt-2 text-sm text-gray-500">Please select an email to display.</p>
        </div>
      {/if}
    </section>

    <!-- Email list-->
    <aside class="block bg-white border-r border-gray-200 shrink-0 order-first">
      <div
        bind:this={listEl}
        class="h-full relative flex flex-col bg-gray-100 {listWidth ? '' : 'w-64 xl:w-80 2xl:w-96'}"
        style={listWidth ? `width: ${listWidth}px; max-width: max(${MIN_LIST_WIDTH}px, calc(100vw - ${MIN_READER_WIDTH}px))` : ''}
      >
        <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
        <div
          role="separator"
          tabindex="0"
          aria-orientation="vertical"
          aria-label="Resize email list"
          aria-valuemin={MIN_LIST_WIDTH}
          aria-valuenow={listWidth ?? undefined}
          title="Drag to resize, double-click to reset"
          onpointerdown={startResize}
          onpointermove={resizeList}
          onpointerup={stopResize}
          onlostpointercapture={stopResize}
          ondblclick={resetListWidth}
          onkeydown={resizeWithKeys}
          class="absolute inset-y-0 -right-1.5 w-2 z-10 cursor-col-resize touch-none select-none hover:bg-indigo-500/40 focus:outline-hidden focus-visible:bg-indigo-500/40 {resizing
            ? 'bg-indigo-500/40'
            : ''}"
        ></div>
        <!-- <div class="shrink-0">
          <div class="px-4 py-3 bg-white flex flex-col justify-center border-b border-gray-200">
            <div class="flex items-baseline justify-between space-x-3">
              <div class="inline-flex items-center justify-center gap-2">
                <h2 class="text-lg font-extrabold text-gray-900">Inbox</h2>
              </div>
              <div class="flex items-center">
                <p class="text-sm  font-bold text-gray-500">
                  {$_emails.length}
                  {$_emails.length == 1 ? 'email' : 'emails'}
                </p>
              </div>
            </div>
          </div>
        </div> -->
        <div class="shrink-0 h-10 pl-3 pr-2 bg-white border-b border-gray-200 flex items-center justify-between">
          <label class="flex items-center gap-2 text-xs text-gray-700 cursor-pointer">
            <input
              type="checkbox"
              checked={allChecked}
              indeterminate={checkedEmails.length > 0 && !allChecked}
              onchange={toggleAllChecked}
              class="h-4 w-4 rounded border-gray-300 text-indigo-600 focus:ring-indigo-500 cursor-pointer"
            />
            {checkedEmails.length ? `${checkedEmails.length} selected` : 'Select all'}
          </label>
          {#if checkedEmails.length}
            <Confirm
              confirmText={checkedEmails.length === 1 ? 'Yes, delete 1 email' : `Yes, delete ${checkedEmails.length} emails`}
              cancelText="No"
            >
              {#snippet children(confirmThis)}
                <button
                  type="button"
                  aria-label="Delete selected emails"
                  disabled={deleting}
                  onclick={() => confirmThis(deleteChecked)}
                  class="flex items-center justify-center text-gray-700 rounded-full h-8 w-8 hover:bg-red-500 hover:text-white disabled:opacity-50"
                >
                  <svg xmlns="http://www.w3.org/2000/svg" class="h-5 w-5" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
                    <path
                      stroke-linecap="round"
                      stroke-linejoin="round"
                      d="M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16"
                    />
                  </svg>
                </button>
              {/snippet}
            </Confirm>
          {/if}
        </div>
        <nav
          aria-label="Message list"
          class="bg-white min-h-0 flex-1 overflow-y-auto"
          style="{$_state.is_mac ? 'height: calc(100vh - 2rem)' : 'height: calc(100vh - 2rem)'};"
        >
          <div class="border-b border-gray-200 divide-y divide-gray-200">
            {#each $_emails as email}
              <div class="relative flex items-stretch {email.key == $_state.emailIndex ? 'bg-blue-50' : 'bg-white hover:bg-cyan-50'}">
                <label class="flex items-center pl-3 pr-1 cursor-pointer">
                  <input
                    type="checkbox"
                    aria-label="Select {email.subject || 'email'}"
                    checked={checkedKeys.includes(email.key)}
                    onchange={() => toggleChecked(email.key)}
                    class="h-4 w-4 rounded border-gray-300 text-indigo-600 focus:ring-indigo-500 cursor-pointer"
                  />
                </label>
                <button
                  type="button"
                  onclick={() => selectMail(email)}
                  class="relative block text-left min-w-0 flex-1 py-4 px-2 focus:outline-hidden {email.key == $_state.emailIndex
                    ? 'cursor-default'
                    : 'cursor-pointer'}"
                >
                  <div class="flex justify-between items-center space-x-3">
                    <div class="min-w-0 flex-1 flex items-start">
                      <div
                        style="margin-top: 0.4rem"
                        class="h-2 w-2 shrink-0 rounded-full mr-2 {email.seen ? 'bg-gray-400/50' : 'bg-green-500'}"></div>
                      <div class="min-w-0 flex-1">
                        <p class="text-sm text-gray-900 truncate font-semibold">
                          {email.subject}
                        </p>
                        <p class="text-xs text-gray-700 truncate">
                          {email.to}
                        </p>
                      </div>
                    </div>
                    <div class="">
                      <svg
                        xmlns="http://www.w3.org/2000/svg"
                        class="h-4 w-4 text-gray-400"
                        fill="none"
                        viewBox="0 0 24 24"
                        stroke="currentColor"
                        stroke-width="2"
                      >
                        <path stroke-linecap="round" stroke-linejoin="round" d="M9 5l7 7-7 7" />
                      </svg>
                    </div>
                  </div>
                </button>
              </div>
            {/each}
          </div>
        </nav>
      </div>
    </aside>
  </div>
{:else}
  <section class="min-w-0 flex-1 h-full flex flex-col items-center justify-center overflow-hidden xl:order-last">
    <div class="text-center">
      <svg
        xmlns="http://www.w3.org/2000/svg"
        class="mx-auto h-10 w-10 text-gray-400"
        fill="none"
        viewBox="0 0 24 24"
        stroke="currentColor"
        stroke-width="2"
      >
        <path
          stroke-linecap="round"
          stroke-linejoin="round"
          d="M20 13V6a2 2 0 00-2-2H6a2 2 0 00-2 2v7m16 0v5a2 2 0 01-2 2H6a2 2 0 01-2-2v-5m16 0h-2.586a1 1 0 00-.707.293l-2.414 2.414a1 1 0 01-.707.293h-3.172a1 1 0 01-.707-.293l-2.414-2.414A1 1 0 006.586 13H4"
        />
      </svg>
      <h3 class="mt-4 font-bold text-gray-700">Inbox is empty!</h3>
      <p class="mt-2 text-sm text-gray-500">There is no email to display.</p>
    </div>
  </section>
{/if}
