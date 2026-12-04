<script lang="ts">
  import type { Snippet } from "svelte";
  import { fade } from "svelte/transition";
  import { pop } from "$lib/motion";

  /** Kerangka dialog bersama: latar gelap + blur, kotak muncul dengan efek pop, Esc / klik latar = tutup. */
  let {
    open,
    label,
    width = 400,
    onclose,
    children,
  }: {
    open: boolean;
    label: string;
    width?: number;
    onclose: () => void;
    children: Snippet;
  } = $props();

  let box = $state<HTMLDivElement>();

  // Fokus ke dialog saat terbuka, supaya tombol keyboard langsung bekerja.
  $effect(() => {
    if (open) box?.querySelector<HTMLElement>("[data-autofocus]")?.focus();
  });
</script>

<svelte:window onkeydown={(e) => open && e.key === "Escape" && onclose()} />

{#if open}
  <div class="backdrop" transition:fade={{ duration: 200 }} onclick={onclose} role="presentation">
    <div
      bind:this={box}
      class="box"
      style="width:{width}px"
      role="dialog"
      aria-modal="true"
      aria-label={label}
      in:pop
      out:fade={{ duration: 140 }}
      onclick={(e) => e.stopPropagation()}
      onkeydown={() => {}}
      tabindex="-1"
    >
      {@render children()}
    </div>
  </div>
{/if}

<style>
  .backdrop {
    position: fixed; inset: 0; z-index: 10;
    display: grid; place-items: center;
    background: rgba(5, 7, 10, 0.6); backdrop-filter: blur(4px);
  }
  .box {
    max-width: 92vw; padding: 20px; outline: 0;
    background: var(--card); border: 1px solid var(--line); border-radius: 14px;
    box-shadow: 0 30px 80px rgba(0, 0, 0, 0.6);
  }
</style>
