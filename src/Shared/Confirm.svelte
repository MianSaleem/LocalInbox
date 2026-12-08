<script>
  import { expoOut } from 'svelte/easing';
  import { fade } from 'svelte/transition';

  import { _ } from '@app/i18n';
  import { _state } from '@stores/AppState';

  let { closeable = false, cancelText = 'Cancel', confirmText = 'Confirm', children = undefined } = $props();

  let showDialog = $state(false);
  let callback = { func: null, args: null };

  $effect(() => {
    if (showDialog) {
      let btn = document.getElementById('confirm-button');
      if (btn) btn.focus();
    }
  });

  function zoom(node, { duration }) {
    return {
      duration,
      css: t => {
        const eased = expoOut(t);
        return `transform: scale(${eased});`;
      },
    };
  }

  function action() {
    showDialog = false;
    callback['func'](...callback['args']);
  }

  function confirm(func, ...args) {
    callback = { func, args };
    showDialog = true;
  }

  async function close() {
    showDialog = false;
  }

  const handle_keydown = e => {
    if (e.key === 'Escape') {
      showDialog = false;
      return;
    }
  };
</script>

{@render children?.(confirm)}
<svelte:window onkeydown={handle_keydown} />

{#if showDialog}
  <div
    class="fixed z-40 {$_state.is_mac ? 'top-7' : 'top-8'} bottom-0 left-0 right-0 overflow-y-auto"
    aria-labelledby="modal-title"
    role="dialog"
    aria-modal="true"
  >
    <div class="flex items-end justify-center min-h-screen px-4 py-0 text-center sm:block sm:p-0">
      <div
        onclick={close}
        transition:fade|global={{ duration: 200 }}
        class="fixed {$_state.is_mac
          ? 'top-8'
          : 'top-8'} bottom-0 left-0 right-0 bg-neutral-500/50 backdrop-blur-xs transition-opacity z-10"
        aria-hidden="true"></div>

      <span class="hidden sm:inline-block sm:align-middle sm:h-screen" aria-hidden="true">&#8203;</span>

      <div
        in:zoom|global={{ duration: 500 }}
        out:fade|global={{ duration: 200 }}
        class="inline-block align-bottom bg-white rounded-lg px-4 pt-5 pb-4 text-left overflow-hidden shadow-xl transform transition-all sm:my-8 sm:align-middle max-w-sm sm:w-full sm:p-6 relative z-20"
      >
        {#if closeable}
          <div class="hidden sm:block absolute top-0 right-0 pt-4 pr-4">
            <button
              type="button"
              onclick={close}
              class="bg-white rounded-md text-neutral-400 hover:text-neutral-500 focus:outline-hidden focus:ring-2 focus:ring-offset-0 focus:ring-indigo-500"
            >
              <span class="sr-only">
                {$_('Close')}
              </span>
              <svg
                class="h-6 w-6"
                xmlns="http://www.w3.org/2000/svg"
                fill="none"
                viewBox="0 0 24 24"
                stroke="currentColor"
                aria-hidden="true"
              >
                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12" />
              </svg>
            </button>
          </div>
        {/if}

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
            <h3 class="text-base leading-6 font-bold text-neutral-900" id="modal-title">
              Are you sure you want to perform this action?
            </h3>
            <div class="mt-2">
              <p class="text-sm text-neutral-500">
                This action can not be undone!
              </p>
            </div>
          </div>
        </div>

        <div class="mt-5 flex flex-row-reverse gap-2">
          <button
            type="button"
            onclick={action}
            class="inline-flex justify-center py-2 px-4 border border-transparent text-sm rounded-md text-white bg-red-600 hover:bg-red-700 focus:outline-hidden focus:ring-2 focus:ring-offset-0 focus:ring-red-300 disabled:opacity-50"
            id="confirm-button"
          >
            {confirmText}
          </button>
          <button
            type="button"
            onclick={close}
            class="inline-flex justify-center py-2 px-4 border border-transparent text-sm rounded-md text-white bg-neutral-700 hover:bg-neutral-600 focus:outline-hidden focus:ring-2 focus:ring-offset-0 focus:ring-indigo-300 disabled:opacity-50"
          >
            {cancelText}
          </button>
        </div>
      </div>
    </div>
  </div>
{/if}
