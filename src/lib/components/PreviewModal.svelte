<script lang="ts">
  import { app } from "$lib/app.svelte";
  import Icon from "./Icon.svelte";
  import Modal from "./Modal.svelte";
  import Receipt from "./Receipt.svelte";

  const close = () => (app.preview = null);
</script>

<Modal open={app.preview !== null} label="Pratinjau Virtual Printer" onclose={close}>
  <header>
    <b><Icon name="virtual" />Virtual Printer — Pratinjau</b>
    <button class="btn sm ghost" onclick={close} data-autofocus>Tutup</button>
  </header>
  <div class="feed"><Receipt text={app.preview ?? ""} paper={app.paper} /></div>
  <p class="hint">Simulasi berhasil · tidak ada kertas yang dipakai</p>
</Modal>

<style>
  header { display: flex; justify-content: space-between; align-items: center; margin-bottom: 14px; }
  header b { display: flex; gap: 8px; align-items: center; }
  /* Struk "keluar" dari printer: terbuka dari atas ke bawah */
  .feed { overflow: hidden; animation: feed 700ms 120ms var(--ease-out) both; }
  @keyframes feed {
    from { clip-path: inset(0 0 100% 0); transform: translateY(-14px); }
    to { clip-path: inset(0 0 0 0); transform: none; }
  }
  .hint { text-align: center; }
</style>
