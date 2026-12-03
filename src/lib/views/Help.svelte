<script lang="ts">
  import { app } from "$lib/app.svelte";
  import CopyButton from "$lib/components/CopyButton.svelte";

  const snippet = $derived(`fetch("${app.apiUrl}/print", {
  method: "POST",
  headers: { "Content-Type": "application/json" },
  body: JSON.stringify({
    printer: "COM9",
    text: "Halo dari web!"
  })
});`);
</script>

<h1 class="rise">Bantuan</h1>
<p class="sub rise">Cara memakai PrintBridge dari aplikasi web.</p>

<div class="card rise" style="--i:1">
  <div class="head"><h3>Contoh cetak dari browser</h3><CopyButton text={snippet} label="Salin kode" /></div>
  <pre>{snippet}</pre>
</div>

<div class="card mt rise" style="--i:2">
  <h3>Format respons</h3>
  <pre>{`{ "success": true, "message": "Print success", "data": null }`}</pre>
</div>

<style>
  .head { display: flex; justify-content: space-between; align-items: center; margin-bottom: 4px; }
  .head h3 { margin: 0; }
  .head + pre { margin-top: 8px; }
</style>
