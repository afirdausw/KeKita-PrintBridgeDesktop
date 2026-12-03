<script lang="ts">
  let { on }: { on: boolean } = $props();
</script>

<span class="dot" class:off={!on}></span>

<style>
  .dot {
    width: 9px; height: 9px; border-radius: 50%; flex: none;
    background: var(--ok);
    animation: pulse 2s infinite;
    transition: background-color var(--dur) var(--ease-out);
  }
  .dot.off { background: var(--err); animation: none; }
  @keyframes pulse {
    0% { box-shadow: 0 0 0 0 rgba(52, 211, 153, 0.55); }
    70% { box-shadow: 0 0 0 8px rgba(52, 211, 153, 0); }
    100% { box-shadow: 0 0 0 0 rgba(52, 211, 153, 0); }
  }
</style>
