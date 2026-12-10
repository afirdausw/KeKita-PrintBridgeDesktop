<script lang="ts">
  import type { Component } from "svelte";
  import type { ViewId } from "$lib/types";
  import { app } from "$lib/app.svelte";
  import { pageIn, pageOut } from "$lib/motion";
  import TitleBar from "$lib/components/TitleBar.svelte";
  import Sidebar, { NAV } from "$lib/components/Sidebar.svelte";
  import MobileHeader from "$lib/components/MobileHeader.svelte";
  import MobileTabs from "$lib/components/MobileTabs.svelte";
  import Toasts from "$lib/components/Toasts.svelte";
  import PreviewModal from "$lib/components/PreviewModal.svelte";
  import ConfirmDialog from "$lib/components/ConfirmDialog.svelte";
  import Splash from "$lib/components/Splash.svelte";
  import Dashboard from "$lib/views/Dashboard.svelte";
  import Printers from "$lib/views/Printers.svelte";
  import Receipts from "$lib/views/Receipts.svelte";
  import PrintText from "$lib/views/PrintText.svelte";
  import Server from "$lib/views/Server.svelte";
  import Logs from "$lib/views/Logs.svelte";
  import Help from "$lib/views/Help.svelte";

  const VIEWS: Record<ViewId, Component> = {
    dashboard: Dashboard, printer: Printers, receipt: Receipts, print: PrintText, server: Server, logs: Logs, help: Help,
  };
  // Urutan menu, dipakai untuk arah transisi halaman (sama di sidebar dan tab bawah).
  app.viewOrder = NAV.map((n) => n.id);

  $effect(() => {
    app.init();
  });

  let main: HTMLElement;
  $effect(() => {
    app.view;
    main?.scrollTo({ top: 0 });
  });

  const Current = $derived(VIEWS[app.view]);
</script>

<!-- Desktop: title bar + sidebar. HP/tablet (Android, atau layar sempit): header + tab bawah. -->
<div class="window" class:mobile={app.mobile}>
  {#if app.mobile}
    <MobileHeader />
  {:else}
    <TitleBar />
  {/if}
  <div class="body">
    {#if !app.mobile}<Sidebar />{/if}
    <main bind:this={main}>
      <div class="stage">
        {#key app.view}
          <section class="page" in:pageIn={{ dir: app.navDir }} out:pageOut={{ dir: app.navDir }}>
            <Current />
          </section>
        {/key}
      </div>
    </main>
  </div>
  {#if app.mobile}<MobileTabs />{/if}
</div>

<Toasts />
<PreviewModal />
<ConfirmDialog />
<Splash />

<style>
  .window { height: 100vh; display: flex; flex-direction: column; background: var(--win); }
  .body { flex: 1; display: flex; min-height: 0; }
  main { flex: 1; overflow: auto; padding: 26px 30px; }
  .mobile main { padding: 18px 14px 24px; overflow-x: hidden; }
  /* Halaman lama & baru bertumpuk di sel grid yang sama saat transisi, jadi tidak ada lompatan layout. */
  .stage { display: grid; }
  .page { grid-area: 1 / 1; min-width: 0; will-change: transform, opacity; }
</style>
