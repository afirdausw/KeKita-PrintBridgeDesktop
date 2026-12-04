<script lang="ts">
  import { fly } from "svelte/transition";
  import { flip } from "svelte/animate";
  import { cubicOut } from "svelte/easing";
  import { app } from "$lib/app.svelte";
  import Icon from "./Icon.svelte";

  let { index = 0 }: { index?: number } = $props();

  const SUGGESTIONS = ["kasir", "dapur", "bar"];
  const suggestions = $derived(
    SUGGESTIONS.filter((s) => !app.roles.some((r) => r.name.trim().toLowerCase() === s)),
  );
  /** Nama printer yang bisa dipilih, termasuk nilai lama yang (sementara) tidak terdeteksi. */
  const options = (current: string) => {
    const names = app.printers.map((p) => p.name);
    return current && !names.includes(current) ? [current, ...names] : names;
  };
  const shortName = (name: string) => name.split(" (")[0];
  const duplicate = (i: number) => {
    const name = app.roles[i].name.trim().toLowerCase();
    return !!name && app.roles.some((r, j) => j !== i && r.name.trim().toLowerCase() === name);
  };
</script>

<div class="card mt rise" style="--i:{index}">
  <h3>Peran printer</h3>
  <p class="intro">
    Kirim <code>"printer": "dapur"</code> dari aplikasi web, dan struk diarahkan ke printer peran itu. Kalau printer
    utama gagal tersambung, struk dialihkan ke cadangan.
  </p>

  {#if app.roles.length}
    <div class="head"><span>Nama peran</span><span>Printer utama</span><span>Cadangan</span><span></span></div>
  {/if}
  <div class="roles">
    {#each app.roles as role, i (role)}
      <div
        class="role"
        animate:flip={{ duration: 300, easing: cubicOut }}
        in:fly={{ y: -10, duration: 320, easing: cubicOut }}
        out:fly={{ x: -24, duration: 200, easing: cubicOut }}
      >
        <input class="inp" class:bad={!role.name.trim() || duplicate(i)} bind:value={role.name} placeholder="mis. dapur" aria-label="Nama peran" />
        <select class="inp" bind:value={role.printer} aria-label="Printer utama {role.name}">
          {#each options(role.printer) as name (name)}<option value={name}>{shortName(name)}</option>{/each}
        </select>
        <select class="inp" bind:value={role.backup} aria-label="Printer cadangan {role.name}">
          <option value="">Tidak ada</option>
          {#each options(role.backup).filter((n) => n !== role.printer) as name (name)}<option value={name}>{shortName(name)}</option>{/each}
        </select>
        <button class="rm" title="Hapus peran" aria-label="Hapus peran {role.name}" onclick={() => app.removeRole(i)}>
          <Icon name="trash" size={15} />
        </button>
      </div>
    {/each}
  </div>

  <div class="row add">
    <button class="btn sm" onclick={() => app.addRole()}><Icon name="plus" size={14} />Tambah peran</button>
    {#each suggestions as s (s)}
      <button class="chip" onclick={() => app.addRole(s)} transition:fly={{ y: 6, duration: 200 }}>+ {s}</button>
    {/each}
  </div>
</div>

<style>
  .intro { color: var(--muted); font-size: 12.5px; margin: -4px 0 14px; }
  .intro code { font: 12px var(--mono); color: var(--text); background: var(--bg); padding: 1px 5px; border-radius: 5px; }

  .head, .role { display: grid; grid-template-columns: 1fr 1.3fr 1.3fr 32px; gap: 8px; align-items: center; }
  .head { font-size: 11px; color: var(--faint); text-transform: uppercase; letter-spacing: 0.06em; font-weight: 600; margin-bottom: 6px; }
  .roles { display: flex; flex-direction: column; gap: 8px; }
  .role .inp { padding: 7px 10px; font-size: 13px; min-width: 0; }
  .inp.bad { border-color: rgba(248, 113, 113, 0.5); }
  select.inp { appearance: none; cursor: pointer; padding-right: 26px; text-overflow: ellipsis;
    background-image: linear-gradient(45deg, transparent 50%, var(--muted) 50%), linear-gradient(135deg, var(--muted) 50%, transparent 50%);
    background-position: calc(100% - 14px) 50%, calc(100% - 9px) 50%; background-size: 5px 5px; background-repeat: no-repeat; }
  select.inp option { background: var(--card2); color: var(--text); }

  .rm {
    width: 32px; height: 32px; display: grid; place-items: center; border: 0; border-radius: 8px;
    background: none; color: var(--muted);
    transition: color var(--dur-fast), background-color var(--dur-fast), transform var(--dur) var(--ease-spring);
  }
  .rm:hover { color: var(--err); background: var(--err-soft); transform: scale(1.08); }

  .add { margin-top: 12px; flex-wrap: wrap; }
  .chip {
    border: 1px dashed var(--line); background: none; border-radius: 99px; padding: 4px 12px;
    color: var(--muted); font-size: 12px; font-weight: 600;
    transition: color var(--dur-fast), border-color var(--dur-fast), background-color var(--dur-fast);
  }
  .chip:hover { color: var(--accent); border-color: var(--accent); background: var(--accent-soft); }
</style>
