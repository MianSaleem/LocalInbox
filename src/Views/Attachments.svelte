<script>
  import { onMount } from 'svelte';
  import { link } from 'svelte-spa-router';
  import Loading from '@shared/Loading.svelte';
  import { openAttachment } from '@helpers/helpers';
  import { _state, _emails, _online } from '@stores/AppState';

  let total = $state(0);
  let loading = $state(true);
  let attachments = $state([]);

  onMount(() => {
    $_emails.map(email => {
      if (email.attachments && email.attachments.length) {
        total += email.attachments.length;
        // email.attachments.map(a => attachments.push(a));
        email.attachments.map(a => {
          attachments = [...attachments, { ...a, to: email.to, subject: email.subject }];
        });
      }
    });
    loading = false;
    // console.table(attachments);
  });
</script>

{#if loading}
  <Loading />
{:else if attachments && attachments.length}
  <section class="flex-1 flex flex-col gap-4 p-4 h-full">
    <div class="flex items-center justify-between">
      <h3 class="font-bold text-lg text-gray-900">Attachments ({total})</h3>
      <div class="flex items-center justify-center gap-4">
        <a
          use:link
          href="/inbox"
          class="inline-flex items-center -my-2 px-2 py-1 border border-transparent rounded-sm shadow-xs text-sm font-bold text-white bg-blue-600 hover:bg-blue-700 focus:outline-hidden focus:ring-2 focus:ring-offset-2 focus:ring-blue-500"
        >
          Go to Inbox
        </a>
      </div>
    </div>
    <div class="flex flex-col items-center justify-center gap-4 pb-4">
      <ul class="bg-white w-full border border-gray-200 rounded-md divide-y divide-gray-200">
        {#each attachments as a}
          <li class="pl-3 pr-4 py-3 flex items-center justify-between text-sm">
            <div class="flex items-start flex-col">
              <div class="flex items-start">
                <svg
                  xmlns="http://www.w3.org/2000/svg"
                  class="shrink-0 h-5 w-5 text-gray-400"
                  fill="none"
                  viewBox="0 0 24 24"
                  stroke="currentColor"
                  stroke-width="2"
                >
                  <path stroke-linecap="round" stroke-linejoin="round" d="M12 8v4m0 4h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z" />
                </svg>
                <span class="ml-2 flex-1 truncate">
                  {a.subject}<br />
                  <span class="text-xs">To: {a.to}</span>
                </span>
              </div>
              <div class="flex items-center mt-1">
                <svg
                  xmlns="http://www.w3.org/2000/svg"
                  class="shrink-0 h-5 w-5 text-gray-400"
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
                <span class="ml-2 text-xs flex-1"> {a.name}</span>
              </div>
            </div>
            <div class="flex items-center">
              <div class="ml-4 shrink-0">
                <button
                  type="button"
                  onclick={() => openAttachment(a.path)}
                  class="inline-flex items-center px-2.5 py-1.5 border border-transparent text-xs font-bold rounded-sm shadow-xs text-white bg-blue-600 hover:bg-blue-700 focus:outline-hidden focus:ring-2 focus:ring-offset-2 focus:ring-blue-500"
                  >Open</button
                >
                <!-- <button on:click={() => openAttachment(a.path)} class="bold text-blue-600 hover:text-blue-500">Open</button> -->
              </div>
            </div>
          </li>
        {/each}
      </ul>
    </div>
  </section>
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
          d="M15.172 7l-6.586 6.586a2 2 0 102.828 2.828l6.414-6.586a4 4 0 00-5.656-5.656l-6.415 6.585a6 6 0 108.486 8.486L20.5 13"
        />
      </svg>
      <h3 class="mt-4 font-bold text-gray-700">No Attachments</h3>
      <p class="mt-2 text-sm text-gray-500">There is no attachment found in your inbox.</p>
    </div>
  </section>
{/if}
