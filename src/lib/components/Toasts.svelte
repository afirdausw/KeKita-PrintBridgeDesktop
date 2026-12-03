<script lang="ts">
  import { fly, fade } from "svelte/transition";
  import { flip } from "svelte/animate";
  import { cubicOut, backOut } from "svelte/easing";
  import { app } from "$lib/app.svelte";
  import StatusDot from "./StatusDot.svelte";
</script>

<div class="stack" aria-live="polite">
  {#each app.toasts as t (t.id)}
    <div
      class="toast {t.tone}"
      animate:flip={{ duration: 260, easing: cubicOut }}
      in:fly={{ y: 18, duration: 320, easing: backOut }}
      out:fade={{ duration: 180 }}
    >
      {#if t.tone === "err"}<span class="mark">!</span>{:else}<StatusDot on={t.tone === "ok"} />{/if}
      {t.message}
    </div>
  {/each}
</div>

<style>
  .stack {
    position: fixed; left: 50%; bottom: 24px; transform: translateX(-50%);
    display: flex; flex-direction: column-reverse; align-items: center; gap: 8px;
    pointer-events: none; z-index: 20;
  }
  .toast {
    display: flex; align-items: center; gap: 10px;
    padding: 10px 16px; border-radius: 10px; font-weight: 600; white-space: nowrap;
    background: var(--card2); border: 1px solid var(--line);
    box-shadow: 0 10px 30px rgba(0, 0, 0, 0.5);
  }
  .toast.err { border-color: rgba(248, 113, 113, 0.4); }
  .mark {
    width: 16px; height: 16px; border-radius: 50%; display: grid; place-items: center;
    background: var(--err); color: #fff; font-size: 11px; font-weight: 700;
  }
</style>
