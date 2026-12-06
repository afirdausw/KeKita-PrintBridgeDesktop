<script lang="ts" generics="T extends string | number">
  let { options, value = $bindable() }: { options: { value: T; label: string }[]; value: T } = $props();
  const index = $derived(Math.max(0, options.findIndex((o) => o.value === value)));
</script>

<div class="seg" role="radiogroup" style="--n:{options.length};--i:{index}">
  <span class="thumb"></span>
  {#each options as o (o.value)}
    <button role="radio" aria-checked={o.value === value} class:on={o.value === value} title={o.label} onclick={() => (value = o.value)}>
      {o.label}
    </button>
  {/each}
</div>

<style>
  .seg {
    position: relative; display: inline-grid; max-width: 100%;
    /* minmax(0, 1fr): kolom boleh menyempit di bawah lebar teks, jadi tidak pernah keluar dari kartu. */
    grid-template-columns: repeat(var(--n), minmax(0, 1fr));
    background: var(--bg); border: 1px solid var(--line); border-radius: 10px; padding: 3px;
  }
  .thumb {
    position: absolute; top: 3px; bottom: 3px; left: 3px;
    width: calc((100% - 6px) / var(--n));
    border-radius: 7px; background: var(--accent);
    box-shadow: 0 4px 14px rgba(91, 140, 255, 0.35);
    transform: translateX(calc(100% * var(--i)));
    transition: transform var(--dur-slow) var(--ease-spring);
  }
  button {
    position: relative; min-width: 0; border: 0; background: none;
    padding: 7px 18px; border-radius: 7px; color: var(--muted); font-weight: 600;
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
    transition: color var(--dur) var(--ease-out);
  }
  button.on { color: #fff; }
  /* Ruang sempit (kolom kartu desktop yang kecil, layar HP): padding ringkas. */
  @media (max-width: 1100px) {
    button { padding: 8px 10px; }
  }
</style>
