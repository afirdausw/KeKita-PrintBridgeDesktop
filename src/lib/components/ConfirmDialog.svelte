<script lang="ts">
  import { app } from "$lib/app.svelte";
  import Icon from "./Icon.svelte";
  import Modal from "./Modal.svelte";

  const req = $derived(app.confirmRequest);
</script>

<Modal
  open={req !== null}
  label={req?.title ?? "Konfirmasi"}
  width={380}
  onclose={() => app.answerConfirm(false)}
>
  {#if req}
    <div class="head">
      <span class="ic" class:danger={req.danger}><Icon name={req.icon ?? "help"} size={20} /></span>
      <h2>{req.title}</h2>
    </div>
    <p>{req.message}</p>
    <div class="actions">
      <button class="btn" onclick={() => app.answerConfirm(false)} data-autofocus>{req.cancelLabel ?? "Batal"}</button>
      <button class="btn" class:danger={req.danger} class:pri={!req.danger} onclick={() => app.answerConfirm(true)}>
        {req.confirmLabel}
      </button>
    </div>
  {/if}
</Modal>

<style>
  .head { display: flex; align-items: center; gap: 12px; margin-bottom: 10px; }
  h2 { font-size: 16px; font-weight: 700; }
  .ic {
    width: 38px; height: 38px; border-radius: 11px; flex: none; display: grid; place-items: center;
    background: var(--accent-soft); color: var(--accent);
  }
  .ic.danger { background: var(--err-soft); color: var(--err); }
  p { color: var(--muted); font-size: 13px; line-height: 1.55; margin-bottom: 18px; }
  .actions { display: flex; justify-content: flex-end; gap: 8px; }
  /* Tombol konfirmasi berbahaya: merah solid supaya jelas berbeda dari "Batal". */
  .actions .btn.danger { background: var(--err); color: #fff; }
  .actions .btn.danger:hover { filter: brightness(1.08); }
</style>
