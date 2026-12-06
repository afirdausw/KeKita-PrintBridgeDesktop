<script lang="ts">
  import { slide } from "svelte/transition";
  import { cubicOut } from "svelte/easing";
  import { app, isTauri, shortName, VIRTUAL_PRINTER } from "$lib/app.svelte";
  import type { ReceiptKind } from "$lib/types";
  import Icon from "$lib/components/Icon.svelte";
  import Switch from "$lib/components/Switch.svelte";
  import Segmented from "$lib/components/Segmented.svelte";
  import Receipt from "$lib/components/Receipt.svelte";
  import StatusDot from "$lib/components/StatusDot.svelte";
  import CopyButton from "$lib/components/CopyButton.svelte";

  const KINDS: { value: ReceiptKind; label: string }[] = [
    { value: "bill", label: "Bill" },
    { value: "order", label: "Dapur" },
    { value: "recap", label: "Recap" },
  ];
  const TEMPLATES: { value: 1 | 2 | 3; label: string }[] = [
    { value: 1, label: "Template 1" },
    { value: 2, label: "Template 2" },
    { value: 3, label: "Template 3" },
  ];
  const LANGS: { value: "indonesia" | "english"; label: string }[] = [
    { value: "indonesia", label: "Indonesia" },
    { value: "english", label: "English" },
  ];
  const INTERVALS = [2, 3, 5, 10].map((s) => ({ value: s, label: `${s} dtk` }));

  let code = $state("");
  let kind = $state<ReceiptKind>("bill");
  let previewText = $state("");

  // Pratinjau dimuat ulang saat jenis struk, kertas, atau pengaturan tersimpan berubah.
  $effect(() => {
    const k = kind;
    app.paper;
    if (isTauri) app.savedVersion;
    else $state.snapshot(app.receipt);
    app.previewReceipt(k).then((t) => (previewText = t)).catch((e) => (previewText = String(e)));
  });


  async function submitCode(e: SubmitEvent) {
    e.preventDefault();
    if (await app.activate(code)) code = "";
  }

  const SNIPPET = `const BRIDGE = "http://127.0.0.1:8080";

// data: JSON transaksi yang sama dengan antrean (tipe "bill" / "order" / "recap")
async function cetakStruk(data) {
  const body = JSON.stringify({ ...data, job_id: data.job_id ?? crypto.randomUUID() });
  try {
    const res = await fetch(\`\${BRIDGE}/receipt\`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body,
    });
    if (res.ok) return; // tercetak langsung
  } catch {}
  await kirimKeAntrean(body); // cadangan: lewat server seperti biasa
}`;
</script>

<h1 class="rise">Struk &amp; Antrean</h1>
<p class="sub rise">Struk dari data transaksi aplikasi web, langsung atau lewat antrean server.</p>

<div class="wrap">
  <div class="col">
    <div class="card rise" style="--i:1">
      <h3>Klien</h3>
      {#if app.client}
        <div class="client">
          <span class="ic"><Icon name="key" /></span>
          <span class="info"><b>{app.client}</b><small>Teraktivasi dengan kode akses</small></span>
          <button class="btn sm ghost" onclick={() => app.deactivate()}>Lepas</button>
        </div>
      {:else}
        <p class="intro">
          Masukkan kode akses dari penyedia aplikasi POS. URL antrean, header/footer, dan logo struk terisi otomatis.
        </p>
        <form class="row" onsubmit={submitCode}>
          <input
            class="inp code"
            bind:value={() => code, (v) => (code = v.toUpperCase())}
            placeholder="KODE AKSES"
            autocomplete="off"
            autocapitalize="characters"
            spellcheck="false"
            aria-label="Kode akses"
          />
          <button class="btn pri" type="submit" disabled={app.activating || !code.trim()}>
            {app.activating ? "Memeriksa…" : "Aktifkan"}
          </button>
        </form>
      {/if}
    </div>

    <div class="card mt rise" style="--i:2">
      <div class="card-head">
        <h3>Mode Antrean</h3>
        <Switch label="Mode Antrean" bind:checked={app.queue.enabled} />
      </div>
      <p class="intro">Ambil job cetak dari server aplikasi web, mis. pesanan dan bill dari tablet waiter.</p>
      {#if app.queue.enabled}
        <div class="qs {app.queueSummary.tone}" transition:slide={{ duration: 240, easing: cubicOut }}>
          <StatusDot on={app.queueSummary.tone === "ok"} />
          <span>{app.queueSummary.text}</span>
        </div>
      {/if}
      <div class="field">
        <label for="qurl">URL server</label>
        <input id="qurl" class="inp mono" bind:value={app.queue.url} placeholder="https://pos.toko.id/api/" spellcheck="false" />
        <small class="note">Dipanggil: <code class="inline">print_queue</code> dan <code class="inline">print_queue_update</code></small>
      </div>
      <div class="field">
        <span class="lbl">Cek setiap</span>
        <Segmented options={INTERVALS} bind:value={app.queue.intervalSecs} />
      </div>
      <div class="field" style="margin:0">
        <label for="qprinter">Cetak ke</label>
        <select id="qprinter" class="inp" bind:value={app.queue.printer}>
          <option value="">Printer aktif ({shortName(app.activePrinter)})</option>
          {#each app.printTargets as t (t.value)}<option value={t.value}>{t.label}</option>{/each}
        </select>
      </div>
    </div>

    <div class="card mt rise" style="--i:3">
      <h3>Format struk</h3>
      <div class="field">
        <span class="lbl">Template</span>
        <Segmented options={TEMPLATES} bind:value={app.receipt.template} />
      </div>
      <div class="field">
        <span class="lbl">Bahasa</span>
        <Segmented options={LANGS} bind:value={app.receipt.language} />
      </div>
      <div class="tg"><div><b>Tanda # di nomor invoice</b><small>mis. #250823001</small></div><Switch label="Tanda #" bind:checked={app.receipt.hashInvoice} /></div>
      <div class="tg"><div><b>Acak nomor invoice</b><small>Dicetak sebagai kode 13 karakter</small></div><Switch label="Acak nomor invoice" bind:checked={app.receipt.randomizeInvoice} /></div>
      <div class="field mt">
        <label for="hdr">Header</label>
        <textarea id="hdr" class="inp" rows="3" bind:value={app.receipt.headerText} placeholder="Nama toko&#10;Alamat"></textarea>
      </div>
      <div class="field" style="margin:0">
        <label for="ftr">Footer</label>
        <textarea id="ftr" class="inp" rows="2" bind:value={app.receipt.footerText}></textarea>
      </div>
      <p class="hint">Header/footer juga diperbarui otomatis kalau aplikasi web mengirim <code class="inline">setting_header</code> / <code class="inline">setting_footer</code>.</p>
    </div>

    <div class="card mt rise" style="--i:4">
      <div class="card-head"><h3>Cetak langsung (Mode Bridge)</h3><CopyButton text={SNIPPET} /></div>
      <p class="intro">
        Aplikasi web di perangkat ini mengirim JSON yang sama ke <code>POST /receipt</code> tanpa lewat server. Sertakan
        <code>job_id</code> supaya struk tidak tercetak dua kali walau jatuh ke antrean.
      </p>
      <pre>{SNIPPET}</pre>
    </div>
  </div>

  <div class="card rise preview" style="--i:2">
    <div class="card-head"><h3>Pratinjau</h3><Segmented options={KINDS} bind:value={kind} /></div>
    <!-- Template struk lebar 45 / 31 kolom, tapi baris angka ("%-35s %10s" di versi Java) 1 karakter lebih panjang. -->
    <Receipt text={previewText} paper={app.paper} cols={app.paper === 80 ? 46 : 32} />
    <div class="row mt">
      <button class="btn pri" disabled={app.printing} onclick={() => app.printSample(kind)}>
        <Icon name="printer" />{app.printing ? "Mencetak…" : "Cetak contoh"}
      </button>
      <span class="hint" style="margin:0">
        ke <b>{app.activePrinter === VIRTUAL_PRINTER ? "Virtual" : shortName(app.activePrinter)}</b> · {app.paper} mm
      </span>
    </div>
  </div>
</div>

<style>
  .wrap { display: grid; gap: 14px; grid-template-columns: minmax(0, 1fr) 380px; align-items: start; }
  .preview { position: sticky; top: 0; }
  @media (max-width: 980px) {
    .wrap { grid-template-columns: minmax(0, 1fr); }
    .preview { position: static; }
  }

  .client {
    display: flex; align-items: center; gap: 12px; padding: 12px 14px;
    border: 1px solid var(--accent); border-radius: 10px; background: var(--accent-soft);
  }
  .client .ic { width: 36px; height: 36px; border-radius: 10px; background: var(--bg); color: var(--accent); display: grid; place-items: center; flex: none; }
  .client .info { flex: 1; min-width: 0; display: flex; flex-direction: column; }
  .client small { color: var(--muted); font-size: 12px; }

  .qs {
    display: flex; align-items: center; gap: 10px; margin-bottom: 14px; padding: 9px 12px;
    border-radius: 9px; font-size: 12.5px; background: var(--card2); color: var(--muted);
  }
  .qs.ok { background: var(--ok-soft); color: var(--ok); }
  .qs.err { background: var(--err-soft); color: var(--err); }
  .qs span { overflow-wrap: anywhere; }

  .lbl { font-size: 12px; color: var(--muted); font-weight: 600; }
  .note { color: var(--faint); font-size: 11.5px; }
  .mono { font-family: var(--mono); font-size: 13px; }
  .code { text-transform: uppercase; letter-spacing: 0.06em; }
  textarea { resize: vertical; font: 13px/1.5 var(--mono); }
  select.inp { cursor: pointer; }
  select.inp option { background: var(--card2); color: var(--text); }
  pre { font-size: 11.5px; white-space: pre; }
</style>
