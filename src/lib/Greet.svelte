<script>
  import { invoke } from '@tauri-apps/api/core';

  let name = '';
  let greetMsg = '';

  async function greet() {
    greetMsg = await invoke('greet', { name });
  }
</script>

<div>
  <div class="row">
    <input id="greet-input" placeholder="Enter a name..." bind:value={name} />
    <button onclick={greet}> Greet </button>
  </div>
  <p>{greetMsg}</p>
</div>
