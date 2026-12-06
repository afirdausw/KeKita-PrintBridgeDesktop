<script lang="ts">
  import { slide } from "svelte/transition";
  import { cubicOut } from "svelte/easing";
  import { app, shortName } from "$lib/app.svelte";
  import Switch from "./Switch.svelte";
  import StatusDot from "./StatusDot.svelte";
  import CopyButton from "./CopyButton.svelte";

  let { index = 0 }: { index?: number } = $props();

  const s = $derived(app.netPrinterStatus);
  const address = $derived(s.address ? `${s.address}:${s.port}` : "");
</script>

<!-- Perangkat ini sebagai printer jaringan (port 9100) untuk perangkat lain di Wi-Fi yang sama. -->
<div class="card mt rise" style="--i:{index}">
  <div class="card-head">
    <h3>Printer Wi-Fi</h3>
    <Switch label="Printer Wi-Fi" bind:checked={app.netPrinter.enabled} />
  </div>
  <p class="intro">
    Bagikan printer ini ke perangkat lain di Wi-Fi yang sama, tanpa server. Di laptop: buka PrintBridge desktop →
    Printer → tambah printer LAN dengan alamat di bawah.
  </p>

  {#if app.netPrinter.enabled}
    <div transition:slide={{ duration: 260, easing: cubicOut }}>
      {#if !app.running}
        <div class="st err">Layanan berhenti. Jalankan layanan supaya printer Wi-Fi aktif.</div>
      {:else if s.error}
        <div class="st err">{s.error}</div>
      {:else if s.active}
        <div class="st ok">
          <StatusDot on={true} />
          <div class="addr">
            <small>Alamat printer</small>
            <code>{address || `alamat-perangkat:${s.port}`}</code>
          </div>
          {#if address}<CopyButton text={address} />{/if}
        </div>
      {:else}
        <div class="st">Menyiapkan…</div>
      {/if}

      <div class="row fields">
        <div class="field port">
          <label for="np-port">Port</label>
          <input id="np-port" class="inp" type="number" min="1024" max="65535" bind:value={app.netPrinter.port} />
        </div>
        <div class="field grow">
          <label for="np-target">Teruskan ke</label>
          <select id="np-target" class="inp" bind:value={app.netPrinter.printer}>
            <option value="">Printer aktif ({shortName(app.activePrinter)})</option>
            <!-- Printer LAN tidak ditawarkan: meneruskan ke sana bisa berputar (lihat print_passthrough_blocking). -->
            {#each app.printTargets.filter((t) => !app.printers.some((p) => p.name === t.value && p.type === "lan")) as t (t.value)}
              <option value={t.value}>{t.label}</option>
            {/each}
          </select>
        </div>
      </div>
      <p class="warn">
        Siapa pun di Wi-Fi yang sama bisa mencetak ke printer ini. Atur IP tetap untuk perangkat ini di router, supaya
        alamatnya tidak berubah.
      </p>
    </div>
  {/if}
</div>

<style>
  .st {
    display: flex; align-items: center; gap: 12px; margin-bottom: 14px; padding: 10px 12px;
    border-radius: 9px; font-size: 12.5px; background: var(--card2); color: var(--muted);
  }
  .st.ok { background: var(--ok-soft); color: var(--ok); }
  .st.err { background: var(--err-soft); color: var(--err); overflow-wrap: anywhere; }
  .addr { flex: 1; min-width: 0; display: flex; flex-direction: column; }
  .addr small { font-size: 11px; opacity: 0.8; }
  .addr code { font: 600 15px var(--mono); color: var(--text); user-select: text; }

  .fields { align-items: flex-start; }
  .port { width: 110px; flex: none; }
  .grow { flex: 1; min-width: 0; }
  select.inp { cursor: pointer; }
  select.inp option { background: var(--card2); color: var(--text); }
  .warn { margin-top: 2px; }
</style>
