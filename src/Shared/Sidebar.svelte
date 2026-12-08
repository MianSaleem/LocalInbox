<script>
  import Confirm from '@shared/Confirm.svelte';
  import { shortcut } from '@helpers/shortcut';
  import { emptyInbox } from '@helpers/helpers';
  import { push, router } from 'svelte-spa-router';
  import { _state, _emails, _online } from '@stores/AppState';

  let confirm = false;
  let items = [
    {
      name: 'Inbox',
      href: '/inbox',
      icon: '<svg xmlns="http://www.w3.org/2000/svg" class="h-5 w-5" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2"><path stroke-linecap="round" stroke-linejoin="round" d="M20 13V6a2 2 0 00-2-2H6a2 2 0 00-2 2v7m16 0v5a2 2 0 01-2 2H6a2 2 0 01-2-2v-5m16 0h-2.586a1 1 0 00-.707.293l-2.414 2.414a1 1 0 01-.707.293h-3.172a1 1 0 01-.707-.293l-2.414-2.414A1 1 0 006.586 13H4" /></svg>',
    },
    {
      name: 'Attachments',
      href: '/attachments',
      icon: '<svg xmlns="http://www.w3.org/2000/svg" class="h-5 w-5" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2"><path stroke-linecap="round" stroke-linejoin="round" d="M15.172 7l-6.586 6.586a2 2 0 102.828 2.828l6.414-6.586a4 4 0 00-5.656-5.656l-6.415 6.585a6 6 0 108.486 8.486L20.5 13" /></svg>',
    },
  ];

  function goto(page) {
    push(page);
  }
</script>

<!-- {#if router.location != '/' && $_state.sidebar} -->
{#if $_state.sidebar}
  <nav id="sidebar" class="block shrink-0 bg-white border-r overflow-y-auto">
    <div
      class="w-12 flex flex-col items-center justify-between space-y-3 content-between"
      style="{$_state.is_mac ? 'height: calc(100vh - 2rem)' : 'height: calc(100vh - 2rem)'};"
    >
      <!-- style="{$_state.is_mac ? 'height: calc(100vh - 1.75rem)' : 'height: calc(100vh - 2rem)'};" -->
      <div class="w-12 flex flex-col pt-3 items-center justify-center space-y-2">
        {#each items as item}
          <button
            type="button"
            onclick={() => goto(item.href)}
            class="shrink-0 inline-flex items-center justify-center h-8 w-8 rounded-lg {router.location == item.href
              ? 'text-gray-700 bg-gray-200'
              : 'text-gray-700 hover:bg-gray-100'}"
          >
            <span class="sr-only">{item.name}</span>
            {@html item.icon}
          </button>
        {/each}
      </div>
      <div class="w-12 flex flex-col py-2 items-center justify-center space-y-3">
        <div class="-mt-2">
          {#if (router.location == '/' || router.location == '/inbox') && $_emails.length}
            <Confirm confirmText="Yes, empty inbox" cancelText="No">
              {#snippet children(confirmThis)}
              <button
                type="button"
                onclick={() => confirmThis(emptyInbox)}
                class="shrink-0 inline-flex items-center justify-center h-8 w-8 rounded-lg {router.location == '/' || router.location == '/inbox'
                  ? 'text-red-500 bg-red-100 hover:text-red-100 hover:bg-red-500'
                  : ''}"
              >
                <span class="sr-only">Empty Inbox</span>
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
          {/if}
        </div>
        <button
          type="button"
          onclick={() => goto('/settings')}
          class="shrink-0 inline-flex items-center justify-center h-8 w-8 rounded-lg {$_state.srvStatus === true
            ? router.location == '/settings'
              ? 'text-gray-700 bg-gray-100'
              : 'text-gray-700 hover:bg-gray-100'
            : router.location == '/settings'
              ? 'text-red-100 bg-red-500'
              : 'text-red-500 bg-red-100 hover:bg-red-100 hover:text-red-500'}"
        >
          <span class="sr-only">Settings</span>
          <svg xmlns="http://www.w3.org/2000/svg" class="h-5 w-5" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
            <path
              stroke-linecap="round"
              stroke-linejoin="round"
              d="M10.325 4.317c.426-1.756 2.924-1.756 3.35 0a1.724 1.724 0 002.573 1.066c1.543-.94 3.31.826 2.37 2.37a1.724 1.724 0 001.065 2.572c1.756.426 1.756 2.924 0 3.35a1.724 1.724 0 00-1.066 2.573c.94 1.543-.826 3.31-2.37 2.37a1.724 1.724 0 00-2.572 1.065c-.426 1.756-2.924 1.756-3.35 0a1.724 1.724 0 00-2.573-1.066c-1.543.94-3.31-.826-2.37-2.37a1.724 1.724 0 00-1.065-2.572c-1.756-.426-1.756-2.924 0-3.35a1.724 1.724 0 001.066-2.573c-.94-1.543.826-3.31 2.37-2.37.996.608 2.296.07 2.572-1.065z"
            />
            <path stroke-linecap="round" stroke-linejoin="round" d="M15 12a3 3 0 11-6 0 3 3 0 016 0z" />
          </svg>
        </button>
      </div>
    </div>
  </nav>
{/if}
