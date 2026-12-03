<script lang="ts">
  import Icon from "./Icon.svelte";
  import { app } from "$lib/app.svelte";

  let { text, label = "Salin" }: { text: string; label?: string } = $props();
  let copied = $state(false);

  async function copy() {
    try {
      await navigator.clipboard.writeText(text);
      copied = true;
      setTimeout(() => (copied = false), 1600);
    } catch {
      app.toast("Gagal menyalin", "err");
    }
  }
</script>

<button class="btn sm ghost" class:copied onclick={copy}>
  <span class="ic"><Icon name={copied ? "check" : "copy"} size={14} /></span>
  {copied ? "Tersalin" : label}
</button>

<style>
  .ic { display: grid; transition: transform var(--dur) var(--ease-spring); }
  .copied { color: var(--ok); }
  .copied .ic { transform: scale(1.15); }
</style>
