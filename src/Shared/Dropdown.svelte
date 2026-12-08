<script>
  import { _ } from '@app/i18n';
  import { fly } from 'svelte/transition';
  import { clickOutside } from '@helpers/clickOutside.js';

  let { button = undefined, children = undefined } = $props();

  // let dropdown;
  let show = $state(false);
  function close() {
    show = false;
  }

  // const handle_keydown = e => {
  //   if (e.key === 'Escape') {
  //     close();
  //     return;
  //   }
  // };
</script>

<!-- <svelte:window on:keydown="{handle_keydown}" /> -->
<!-- bind:this="{dropdown}" -->
<div use:clickOutside onclick_outside={close} class="relative z-10 flex justify-end items-center">
  <button
    type="button"
    onclick={() => (show = !show)}
    class="flex items-center justify-center"
    id="project-options-menu-0-button"
    aria-expanded={show}
    aria-haspopup="true"
  >
    {#if button}
      {@render button()}
    {:else}
      <span
        class="w-8 h-8 bg-white dark:bg-neutral-900 inline-flex items-center justify-center text-neutral-400 rounded-full hover:text-neutral-500"
      >
        <span class="sr-only">Open options</span>
        <svg class="w-5 h-5" xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="currentColor" aria-hidden="true">
          <path d="M10 6a2 2 0 110-4 2 2 0 010 4zM10 12a2 2 0 110-4 2 2 0 010 4zM10 18a2 2 0 110-4 2 2 0 010 4z" />
        </svg>
      </span>
    {/if}
  </button>

  {#if show}
    <div transition:fly|global={{ x: 20, duration: 200 }} class="z-10 origin-bottom-left absolute -left-4 bottom-8 drop-shadow-lg">
      {#if children}
        {@render children()}
      {:else}
        <div
          class="mx-3 w-48 mt-1 rounded-md shadow-lg bg-white dark:bg-neutral-700 divide-y divide-neutral-200 dark:divide-neutral-600 focus:outline-hidden"
          role="menu"
          aria-orientation="vertical"
          aria-labelledby="project-options-menu-0-button"
          tabindex="-1"
        >
          <div class="py-1" role="none">
            <!-- Active: "bg-neutral-100 text-neutral-900", Not Active: "text-neutral-700 dark:text-neutral-300" -->
            <a
              href="/#"
              class="text-neutral-700 dark:text-neutral-300 group flex items-center px-4 py-2 text-sm"
              role="menuitem"
              tabindex="-1"
              id="project-options-menu-0-item-0"
            >
              <!-- Heroicon name: solid/pencil-alt -->
              <svg
                class="mr-3 h-5 w-5 text-neutral-400 group-hover:text-neutral-500"
                xmlns="http://www.w3.org/2000/svg"
                viewBox="0 0 20 20"
                fill="currentColor"
                aria-hidden="true"
              >
                <path d="M17.414 2.586a2 2 0 00-2.828 0L7 10.172V13h2.828l7.586-7.586a2 2 0 000-2.828z" />
                <path
                  fill-rule="evenodd"
                  d="M2 6a2 2 0 012-2h4a1 1 0 010 2H4v10h10v-4a1 1 0 112 0v4a2 2 0 01-2 2H4a2 2 0 01-2-2V6z"
                  clip-rule="evenodd"
                />
              </svg>
              Edit
            </a>
            <a
              href="/#"
              class="text-neutral-700 dark:text-neutral-300 group flex items-center px-4 py-2 text-sm"
              role="menuitem"
              tabindex="-1"
              id="project-options-menu-0-item-1"
            >
              <!-- Heroicon name: solid/duplicate -->
              <svg
                class="mr-3 h-5 w-5 text-neutral-400 group-hover:text-neutral-500"
                xmlns="http://www.w3.org/2000/svg"
                viewBox="0 0 20 20"
                fill="currentColor"
                aria-hidden="true"
              >
                <path d="M7 9a2 2 0 012-2h6a2 2 0 012 2v6a2 2 0 01-2 2H9a2 2 0 01-2-2V9z" />
                <path d="M5 3a2 2 0 00-2 2v6a2 2 0 002 2V5h8a2 2 0 00-2-2H5z" />
              </svg>
              Duplicate
            </a>
            <a
              href="/#"
              class="text-neutral-700 dark:text-neutral-300 group flex items-center px-4 py-2 text-sm"
              role="menuitem"
              tabindex="-1"
              id="project-options-menu-0-item-2"
            >
              <!-- Heroicon name: solid/user-add -->
              <svg
                class="mr-3 h-5 w-5 text-neutral-400 group-hover:text-neutral-500"
                xmlns="http://www.w3.org/2000/svg"
                viewBox="0 0 20 20"
                fill="currentColor"
                aria-hidden="true"
              >
                <path
                  d="M8 9a3 3 0 100-6 3 3 0 000 6zM8 11a6 6 0 016 6H2a6 6 0 016-6zM16 7a1 1 0 10-2 0v1h-1a1 1 0 100 2h1v1a1 1 0 102 0v-1h1a1 1 0 100-2h-1V7z"
                />
              </svg>
              Share
            </a>
          </div>
          <div class="py-1" role="none">
            <a
              href="/#"
              class="text-neutral-700 dark:text-neutral-300 group flex items-center px-4 py-2 text-sm"
              role="menuitem"
              tabindex="-1"
              id="project-options-menu-0-item-3"
            >
              <!-- Heroicon name: solid/trash -->
              <svg
                class="mr-3 h-5 w-5 text-neutral-400 group-hover:text-neutral-500"
                xmlns="http://www.w3.org/2000/svg"
                viewBox="0 0 20 20"
                fill="currentColor"
                aria-hidden="true"
              >
                <path
                  fill-rule="evenodd"
                  d="M9 2a1 1 0 00-.894.553L7.382 4H4a1 1 0 000 2v10a2 2 0 002 2h8a2 2 0 002-2V6a1 1 0 100-2h-3.382l-.724-1.447A1 1 0 0011 2H9zM7 8a1 1 0 012 0v6a1 1 0 11-2 0V8zm5-1a1 1 0 00-1 1v6a1 1 0 102 0V8a1 1 0 00-1-1z"
                  clip-rule="evenodd"
                />
              </svg>
              Delete
            </a>
          </div>
        </div>
      {/if}
    </div>
  {/if}
</div>
