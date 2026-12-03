<script lang="ts">
  import { app } from "$lib/app.svelte";
  import Icon from "$lib/components/Icon.svelte";
  import Receipt from "$lib/components/Receipt.svelte";

  let text = $state(`TOKO SEJAHTERA
Jl. Merdeka No. 10
--------------------------------
Kopi Susu          2   30.000
Roti Bakar         1   18.000
--------------------------------
TOTAL                  48.000
Terima kasih!`);
</script>

<h1 class="rise">Cetak Teks</h1>
<p class="sub rise">Kirim teks langsung ke printer aktif.</p>

<div class="wrap">
  <div class="card rise" style="--i:1">
    <div class="field">
      <label for="txt">Teks struk</label>
      <textarea id="txt" class="inp" bind:value={text} spellcheck="false"></textarea>
    </div>
    <div class="row">
      <button class="btn pri" disabled={!text.trim() || app.printing} onclick={() => app.print(text)}><Icon name="printer" />{app.printing ? "Mencetak…" : "Cetak"}</button>
      <span class="hint" style="margin:0">ke <b>{app.activePrinter.split(" ")[0]}</b> · {app.paper} mm</span>
    </div>
  </div>
  <div class="card rise" style="--i:2">
    <h3>Pratinjau</h3>
    <Receipt {text} paper={app.paper} />
  </div>
</div>

<style>
  .wrap { display: grid; gap: 14px; grid-template-columns: minmax(0, 1fr) 380px; }
  textarea { min-height: 260px; resize: vertical; font: 13px/1.5 var(--mono); }
</style>
