<script>
  import { onMount } from 'svelte';
  import { _updater, checkForUpdate, installUpdate, restartApp } from '@stores/Updater';

  const button =
    'inline-flex justify-center rounded-md px-4 py-2 text-sm font-bold text-white bg-blue-600 hover:bg-blue-700 focus:outline-hidden focus:ring-2 focus:ring-blue-300';

  let percent = $derived($_updater.total ? Math.min(100, Math.round(($_updater.downloaded / $_updater.total) * 100)) : null);

  const mb = bytes => `${(bytes / 1024 / 1024).toFixed(1)} MB`;

  onMount(() => {
    checkForUpdate();
  });
</script>

<div class="text-sm text-center text-gray-700" aria-live="polite">
  {#if $_updater.status === 'idle' || $_updater.status === 'checking'}
    <p class="flex items-center justify-center gap-2">
      <svg class="animate-spin h-4 w-4" xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" aria-hidden="true">
        <circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4"></circle>
        <path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4z"></path>
      </svg>
      Checking for updates…
    </p>
  {:else if $_updater.status === 'current'}
    <p>You are using the latest version.</p>
    <button type="button" class="mt-1 text-blue-600 hover:text-blue-700 cursor-pointer" onclick={checkForUpdate}>Check again</button>
  {:else if $_updater.status === 'available'}
    <p class="mb-3">Version <span class="font-bold">{$_updater.version}</span> is available.</p>
    {#if $_updater.notes}
      <p class="mb-3 max-h-32 overflow-y-auto whitespace-pre-wrap text-left text-xs bg-gray-100 rounded-md p-2">{$_updater.notes}</p>
    {/if}
    <button type="button" class={button} onclick={installUpdate}>Update now</button>
  {:else if $_updater.status === 'downloading'}
    <p class="mb-2">Downloading version {$_updater.version}…</p>
    <div
      role="progressbar"
      aria-label="Download progress"
      aria-valuemin="0"
      aria-valuemax="100"
      aria-valuenow={percent ?? undefined}
      class="h-2 w-full rounded-full bg-gray-200 overflow-hidden"
    >
      <div class="h-full rounded-full bg-blue-600 {percent === null ? 'w-full animate-pulse' : ''}" style={percent === null ? '' : `width: ${percent}%`}></div>
    </div>
    <p class="mt-1 text-xs text-gray-500">
      {percent === null ? mb($_updater.downloaded) : `${percent}% (${mb($_updater.downloaded)} of ${mb($_updater.total)})`}
    </p>
    <p class="mt-2 text-xs text-gray-500">You can close this window and keep working.</p>
  {:else if $_updater.status === 'installing'}
    <p class="animate-pulse">Installing version {$_updater.version}…</p>
  {:else if $_updater.status === 'ready'}
    <p class="mb-3">Version <span class="font-bold">{$_updater.version}</span> is installed. Restart to start using it.</p>
    <button type="button" class={button} onclick={restartApp}>Restart now</button>
  {:else}
    <p class="text-red-600 break-words">{$_updater.error}</p>
    <button type="button" class="mt-1 text-blue-600 hover:text-blue-700 cursor-pointer" onclick={checkForUpdate}>Try again</button>
  {/if}
</div>
