<script>
  import { flip } from 'svelte/animate';
  import { fly } from 'svelte/transition';

  import { _ } from '@app/i18n';
  import { notifications } from '@stores/Notifications';

  let {
    themes = {
      error: 'bg-red-200 text-red-800 dark:bg-red-600 dark:text-red-100',
      success: 'bg-green-200 text-green-800 dark:bg-green-600 dark:text-green-100',
      warning: 'bg-yellow-200 text-yellow-800 dark:bg-yellow-600 dark:text-yellow-100',
      info: 'bg-indigo-200 text-indigo-800 dark:bg-indigo-600 dark:text-indigo-100',
      default: 'bg-neutral-200 text-neutral-800 dark:bg-neutral-600 dark:text-neutral-100',
    },
  } = $props();
</script>

{#if $notifications && $notifications.length}
  <div
    aria-live="assertive"
    class="print:hidden z-40 fixed top-8 bottom-0 left-0 right-0 flex items-end px-4 py-6 pointer-events-none sm:p-6 sm:items-start"
  >
    <div class="w-full flex flex-col items-center space-y-4 sm:items-end">
      {#each $notifications as notification (notification.id)}
        <div
          animate:flip
          transition:fly|global={{ x: 30 }}
          class="max-w-xs w-full {themes[notification.type]} shadow-lg rounded-lg pointer-events-auto overflow-hidden"
        >
          <div class="p-4">
            <div class="flex items-start">
              <div class="shrink-0">
                {#if notification.type == 'success'}
                  <svg
                    class="h-6 w-6"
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
                      d="M9 12l2 2 4-4m6 2a9 9 0 11-18 0 9 9 0 0118 0z"
                    />
                  </svg>
                {:else if notification.type == 'error'}
                  <svg xmlns="http://www.w3.org/2000/svg" class="h-6 w-6" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                    <path
                      stroke-linecap="round"
                      stroke-linejoin="round"
                      stroke-width="2"
                      d="M10 14l2-2m0 0l2-2m-2 2l-2-2m2 2l2 2m7-2a9 9 0 11-18 0 9 9 0 0118 0z"
                    />
                  </svg>
                {:else}
                  <svg xmlns="http://www.w3.org/2000/svg" class="h-6 w-6" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                    <path
                      stroke-linecap="round"
                      stroke-linejoin="round"
                      stroke-width="2"
                      d="M12 8v4m0 4h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z"
                    />
                  </svg>
                {/if}
              </div>
              <div class="ml-3 w-0 flex-1">
                {#if notification.title}
                  <p class="text-basefont-bold">
                    {notification.title}
                  </p>
                {/if}
                {#if notification.body}
                  <p class="mt-1 text-sm">
                    {notification.body}
                  </p>
                {/if}
              </div>
              <div class="ml-4 shrink-0 flex">
                <button
                  onclick={() => notifications.hide(notification.id)}
                  class="rounded-md inline-flex text-neutral-400 hover:text-neutral-500 dark:text-neutral-300 dark:hover:text-neutral-100 focus:outline-hidden focus:ring-2 focus:ring-offset-0 focus:ring-indigo-500"
                >
                  <span class="sr-only">Close</span>
                  <svg class="h-5 w-5" xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="currentColor" aria-hidden="true">
                    <path
                      fill-rule="evenodd"
                      d="M4.293 4.293a1 1 0 011.414 0L10 8.586l4.293-4.293a1 1 0 111.414 1.414L11.414 10l4.293 4.293a1 1 0 01-1.414 1.414L10 11.414l-4.293 4.293a1 1 0 01-1.414-1.414L8.586 10 4.293 5.707a1 1 0 010-1.414z"
                      clip-rule="evenodd"
                    />
                  </svg>
                </button>
              </div>
            </div>
          </div>
        </div>
      {/each}
    </div>
  </div>
{/if}
