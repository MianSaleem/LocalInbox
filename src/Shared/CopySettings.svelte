<script>
  import { fly } from 'svelte/transition';
  import { writeText } from '@tauri-apps/plugin-clipboard-manager';

  let copy = $state(null);
  let show = $state(false);
  async function copySettings() {
    // console.log(copy.nextElementSibling.innerText);
    await writeText(copy.nextElementSibling.innerText);
    show = true;
    setTimeout(() => (show = false), 2000);
  }
</script>

<button
  bind:this={copy}
  onclick={() => copySettings()}
  class="absolute top-0 right-0 flex items-center overflow-hidden transition-all duration-500 rounded-tr-md rounded-bl-md p-1.5"
>
  {#if show}
    <svg
      class="h-5 w-5 text-green-500"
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
    <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" class="h-5 w-5">
      <path
        stroke-linecap="round"
        stroke-linejoin="round"
        d="M15.666 3.888A2.25 2.25 0 0 0 13.5 2.25h-3c-1.03 0-1.9.693-2.166 1.638m7.332 0c.055.194.084.4.084.612v0a.75.75 0 0 1-.75.75H9a.75.75 0 0 1-.75-.75v0c0-.212.03-.418.084-.612m7.332 0c.646.049 1.288.11 1.927.184 1.1.128 1.907 1.077 1.907 2.185V19.5a2.25 2.25 0 0 1-2.25 2.25H6.75A2.25 2.25 0 0 1 4.5 19.5V6.257c0-1.108.806-2.057 1.907-2.185a48.208 48.208 0 0 1 1.927-.184"
      />
    </svg>
  {/if}
</button>
