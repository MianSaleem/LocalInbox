<script>
  import { fade } from 'svelte/transition';
  import { expoOut } from 'svelte/easing';
  import { onDestroy } from 'svelte';

  import { _ } from '@app/i18n';
  import { _state } from '@stores/AppState';

  let { backdrop = true, closeable = true, maxWidth = 'max-w-md', onclose = undefined, children = undefined, footer = undefined } = $props();

  let modal = $state(null);
  const close = () => onclose?.();

  function zoom(node, { duration }) {
    return {
      duration,
      css: t => {
        const eased = expoOut(t);
        return `transform: scale(${eased});`;
      },
    };
  }

  const handle_keydown = e => {
    if (e.key === 'Escape') {
      close();
      return;
    }

    if (e.key === 'Tab') {
      // trap focus
      const nodes = modal.querySelectorAll('*');
      const tabbable = Array.from(nodes).filter(n => n.tabIndex >= 0);

      let index = tabbable.indexOf(document.activeElement);
      if (index === -1 && e.shiftKey) index = 0;

      index += tabbable.length + (e.shiftKey ? -1 : 1);
      index %= tabbable.length;

      tabbable[index].focus();
      e.preventDefault();
    }
  };

  const previously_focused = typeof document !== 'undefined' && /** @type {HTMLElement | null} */ (document.activeElement);

  if (previously_focused) {
    onDestroy(() => {
      previously_focused.focus();
    });
  }
</script>

<svelte:window onkeydown={handle_keydown} />

<div
  bind:this={modal}
  class="modal fixed z-50 {$_state.is_mac
    ? 'top-8'
    : 'top-8'} bottom-0 left-0 right-0 overflow-y-auto print:static print:block print:bg-white print:shadow-none print:w-full print:h-full print:max-w-full print:max-h-full print:overflow-auto"
>
  <div
    style="min-height: calc(100vh - 2rem);"
    class="modal-overlay px-4 p-0 text-center print:block print:bg-white print:dark:bg-white print:shadow-none print:w-full print:h-full print:max-w-full print:max-h-full print:overflow-auto"
  >
    <div
      transition:fade|global={{ duration: 200 }}
      role="presentation"
      onclick={() => (backdrop ? close() : '')}
      class="print:hidden fixed {$_state.is_mac
        ? 'top-8'
        : 'top-8'} bottom-0 z-10 left-0 right-0 bg-gray-500/50 backdrop-blur-xs transition-opacity"></div>

    <span class="print:hidden hidden md:inline-block align-middle" style="height: calc(100vh - 2rem);">&#8203;</span>

    <div
      in:zoom|global={{ duration: 400 }}
      out:fade|global={{ duration: 200 }}
      class="inline-block bg-white print:dark:bg-white rounded-lg text-left overflow-hidden shadow-xl transform transition-all my-8 align-middle w-full p-6 {maxWidth} print:block print:bg-white print:shadow-none print:w-full print:h-full print:max-w-full print:max-h-full print:overflow-auto relative z-20"
    >
      {#if closeable}
        <div class="block absolute top-0 right-0 pt-4 pr-4">
          <button
            type="button"
            onclick={close}
            class="print:hidden bg-white print:dark:bg-white rounded-md text-gray-400 hover:text-gray-500 focus:outline-hidden focus:ring-2 focus:ring-offset-0 focus:ring-indigo-500"
          >
            <span class="sr-only">Close</span>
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
      {#if children}
        {@render children()}
      {:else}
        <div class="flex items-start">
          <div class="mx-auto shrink-0 flex items-center justify-center rounded-full bg-red-100 sm:mx-0 h-10 w-10">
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
          <div class="mt-0 ml-4 text-left">
            <h3 class="text-lg leading-6 font-bold text-gray-900" id="modal-title">
              {$_('Deactivate account')}
            </h3>
            <div class="mt-2">
              <p class="text-sm text-gray-500">
                {$_(
                  'Are you sure you want to deactivate your account? All of your data will be permanently removed from our servers forever. This action cannot be undone.'
                )}
              </p>
            </div>
          </div>
        </div>
      {/if}
      {#if footer}
        {@render footer()}
      {/if}
    </div>
  </div>
</div>
