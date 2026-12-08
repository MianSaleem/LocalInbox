<script>
import { fly } from 'svelte/transition';

let { title = '', tipClasses = '', placement = 'top', parentWidth = 'w-full', children = undefined } = $props();

let show = $state(false);
let posClasses = $derived(
  placement == 'bottom'
    ? 'top-full left-1/2 -translate-x-1/2'
    : placement == 'left'
      ? 'top-1/2 right-full -translate-y-1/2'
      : placement == 'right'
        ? 'top-1/2 left-full -translate-y-1/2'
        : 'bottom-full left-1/2 -translate-x-1/2'
);
</script>

<div
  role="presentation"
  class="relative {parentWidth}"
  onclick="{() => (show = false)}"
  onmouseenter="{() => (show = true)}"
  onmouseleave="{() => (show = false)}">
  {@render children?.()}
  {#if show}
    <div
      transition:fly|global="{{ duration: 200, y: 15 }}"
      class="inline-block text-center max-w-xs absolute z-20 p-1 mb-1 rounded-sm shadow-lg bg-neutral-300 dark:bg-neutral-700 {tipClasses} {posClasses}">
      <span class="inline-block">{title}</span>
    </div>
  {/if}
</div>
