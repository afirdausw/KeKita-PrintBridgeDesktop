<script lang="ts">
  import Icon from "./Icon.svelte";

  const isTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

  async function win(action: "minimize" | "toggleMaximize" | "close") {
    if (!isTauri) return;
    const { getCurrentWindow } = await import("@tauri-apps/api/window");
    await getCurrentWindow()[action]();
  }
</script>

<header class="titlebar" data-tauri-drag-region>
  <div class="title" data-tauri-drag-region>
    <span class="logo"></span><b data-tauri-drag-region>PrintBridge</b>
  </div>
  <div class="controls">
    <button title="Minimalkan" onclick={() => win("minimize")}><Icon name="minimize" size={14} /></button>
    <button title="Maksimalkan" onclick={() => win("toggleMaximize")}><Icon name="maximize" size={13} /></button>
    <button class="close" title="Tutup" onclick={() => win("close")}><Icon name="close" size={14} /></button>
  </div>
</header>

<style>
  .titlebar {
    height: 38px; flex: none;
    display: flex; align-items: center; justify-content: space-between;
    padding-left: 14px;
    background: var(--side); border-bottom: 1px solid var(--line);
    font-size: 12px; color: var(--muted);
  }
  .title { display: flex; align-items: center; gap: 8px; height: 100%; }
  .title b { color: var(--text); font-weight: 600; }
  .logo { width: 16px; height: 16px; border-radius: 5px; background: linear-gradient(135deg, var(--accent), var(--accent2)); }
  .controls { display: flex; height: 100%; }
  .controls button {
    width: 46px; height: 100%; display: grid; place-items: center;
    border: 0; background: none; color: var(--muted);
    transition: background-color var(--dur-fast), color var(--dur-fast);
  }
  .controls button:hover { background: var(--card2); color: var(--text); }
  .controls .close:hover { background: #c42b1c; color: #fff; }
</style>
