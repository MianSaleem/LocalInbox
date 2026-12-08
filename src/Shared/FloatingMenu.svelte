<script>
  import { scale } from 'svelte/transition';
  import Confirm from '@shared/Confirm.svelte';
  import { shortcut } from '@helpers/shortcut';
  import { emptyInbox } from '@helpers/helpers';
  import { push, router } from 'svelte-spa-router';
  import { clickOutside } from '@helpers/clickOutside.js';
  import { _state, _emails, _online } from '@stores/AppState';

  let showMenu = $state(false);
  let items = [
    {
      name: 'Inbox',
      href: '/inbox',
      icon: '<svg xmlns="http://www.w3.org/2000/svg" class="h-5 w-5 mr-3" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2"><path stroke-linecap="round" stroke-linejoin="round" d="M20 13V6a2 2 0 00-2-2H6a2 2 0 00-2 2v7m16 0v5a2 2 0 01-2 2H6a2 2 0 01-2-2v-5m16 0h-2.586a1 1 0 00-.707.293l-2.414 2.414a1 1 0 01-.707.293h-3.172a1 1 0 01-.707-.293l-2.414-2.414A1 1 0 006.586 13H4" /></svg>',
    },
    {
      name: 'Attachments',
      href: '/attachments',
      icon: '<svg xmlns="http://www.w3.org/2000/svg" class="h-5 w-5 mr-3" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2"><path stroke-linecap="round" stroke-linejoin="round" d="M15.172 7l-6.586 6.586a2 2 0 102.828 2.828l6.414-6.586a4 4 0 00-5.656-5.656l-6.415 6.585a6 6 0 108.486 8.486L20.5 13" /></svg>',
    },
    {
      name: 'Settings',
      href: '/settings',
      icon: '<svg xmlns="http://www.w3.org/2000/svg" class="h-5 w-5 mr-3" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2"><path stroke-linecap="round" stroke-linejoin="round" d="M10.325 4.317c.426-1.756 2.924-1.756 3.35 0a1.724 1.724 0 002.573 1.066c1.543-.94 3.31.826 2.37 2.37a1.724 1.724 0 001.065 2.572c1.756.426 1.756 2.924 0 3.35a1.724 1.724 0 00-1.066 2.573c.94 1.543-.826 3.31-2.37 2.37a1.724 1.724 0 00-2.572 1.065c-.426 1.756-2.924 1.756-3.35 0a1.724 1.724 0 00-2.573-1.066c-1.543.94-3.31-.826-2.37-2.37a1.724 1.724 0 00-1.065-2.572c-1.756-.426-1.756-2.924 0-3.35a1.724 1.724 0 001.066-2.573c-.94-1.543.826-3.31 2.37-2.37.996.608 2.296.07 2.572-1.065z" /><path stroke-linecap="round" stroke-linejoin="round" d="M15 12a3 3 0 11-6 0 3 3 0 016 0z" /></svg>',
    },
  ];

  function goto(page) {
    showMenu = false;
    push(page);
  }

  async function emptyInboxNow() {
    showMenu = false;
    await emptyInbox();
  }
</script>

<!-- {#if router.location != '/' && $_state.floatingMenu} -->
{#if $_state.floatingMenu}
  <div class="fixed bottom-4 right-4 inline-block text-left" use:clickOutside onclick_outside={() => (showMenu = false)}>
    <div class="relative z-20">
      <button
        type="button"
        onclick={() => (showMenu = !showMenu)}
        use:shortcut={{ control: true, shift: true, code: 'KeyM' }}
        class="bg-gray-800 p-1.5 rounded-full flex items-center text-gray-200 hover:text-white focus:outline-hidden focus:ring-2 focus:ring-offset-2 focus:ring-offset-gray-100 focus:ring-indigo-500"
      >
        <span class="sr-only">Open Floating Menu</span>
        {#if showMenu}
          <svg xmlns="http://www.w3.org/2000/svg" class="h-5 w-5" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
            <path stroke-linecap="round" stroke-linejoin="round" d="M6 18L18 6M6 6l12 12" />
          </svg>
        {:else}
          <svg xmlns="http://www.w3.org/2000/svg" class="h-5 w-5" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
            <path stroke-linecap="round" stroke-linejoin="round" d="M4 6h16M4 12h16M4 18h16" />
          </svg>
        {/if}
      </button>
    </div>
    {#if showMenu}
      <!-- transition:fly|global={{ y: 20, duration: 200 }} -->
      <div role="presentation" class="w-full h-screen fixed inset-0 transition-opacity z-10" onclick={() => (showMenu = false)}></div>
      <div
        transition:scale|global={{ duration: 200, delay: 0, opacity: 0, start: 0 }}
        class="z-20 origin-bottom-right absolute bottom-full right-0 mb-4 w-40 rounded-lg shadow-lg bg-white ring-1 ring-black/5 focus:outline-hidden"
        role="menu"
        aria-orientation="vertical"
        aria-labelledby="menu-button"
        tabindex="-1"
      >
        <div class="py-1" role="none">
          {#each items as item}
            <button
              type="button"
              onclick={() => goto(item.href)}
              class="w-full text-left  flex items-center px-4 py-2 text-sm {router.location == item.href
                ? 'text-gray-900 bg-gray-100'
                : 'text-gray-700 hover:bg-gray-100 hover:text-gray-900'}"
            >
              {@html item.icon}
              {item.name}
            </button>
          {/each}
          {#if (router.location == '/' || router.location == '/inbox') && $_emails.length}
            <div class="border-t my-1"></div>
            <Confirm confirmText="Yes, empty inbox" cancelText="No">
              {#snippet children(confirmThis)}
              <button
                type="button"
                onclick={() => confirmThis(emptyInboxNow)}
                class="w-full text-left text-gray-700 flex items-center px-4 py-2 text-sm hover:bg-red-500 hover:text-white"
              >
                <svg
                  xmlns="http://www.w3.org/2000/svg"
                  class="h-5 w-5 mr-3"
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
          {/if}
        </div>
      </div>
    {/if}
  </div>
{/if}
