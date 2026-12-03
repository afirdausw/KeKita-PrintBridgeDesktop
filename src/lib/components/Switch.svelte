<script lang="ts">
  let { checked = $bindable(false), label }: { checked?: boolean; label: string } = $props();
</script>

<button
  class="sw"
  class:on={checked}
  role="switch"
  aria-checked={checked}
  aria-label={label}
  onclick={() => (checked = !checked)}
></button>

<style>
  .sw {
    width: 42px; height: 24px; border-radius: 99px; flex: none;
    background: var(--line); position: relative; border: 0;
    transition: background-color var(--dur) var(--ease-out);
  }
  .sw::after {
    content: ""; position: absolute; top: 3px; left: 3px;
    width: 18px; height: 18px; border-radius: 50%; background: #fff;
    box-shadow: 0 1px 3px rgba(0, 0, 0, 0.35);
    transition: transform var(--dur) var(--ease-spring), width var(--dur-fast) var(--ease-out);
  }
  .sw:active::after { width: 22px; }
  .sw.on { background: var(--accent); }
  .sw.on::after { transform: translateX(18px); }
  .sw.on:active::after { transform: translateX(14px); }
</style>
