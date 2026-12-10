<script lang="ts">
  // Splash saat aplikasi dibuka (khusus Android): logo muncul, ikon printer tergambar, struk keluar dari bawah
  // logo, lalu splash memudar membuka tampilan utama. Ditutup setelah animasi selesai DAN data awal termuat.
  // Desktop tidak memakai splash: jendela sudah siap di bawah 1 detik dan app biasanya berjalan di tray.
  import { onMount } from "svelte";
  import { app } from "$lib/app.svelte";
  import { reduced, splashOut } from "$lib/motion";

  /** Lama minimum: sampai animasi logo selesai (ms). */
  const MIN_MS = 1200;
  /** Batas maksimal kalau backend lambat memuat, supaya pengguna tidak tertahan. */
  const MAX_MS = 4000;

  // Dicek dari user agent, bukan `app.platform`: platform baru diketahui setelah data backend termuat,
  // sedangkan splash harus tampil sejak frame pertama.
  let show = $state(typeof navigator !== "undefined" && /Android/i.test(navigator.userAgent));
  let minDone = $state(false);

  onMount(() => {
    if (!show) return;
    const timers = [
      setTimeout(() => (minDone = true), reduced() ? 400 : MIN_MS),
      setTimeout(() => (show = false), MAX_MS),
    ];
    return () => timers.forEach(clearTimeout);
  });

  $effect(() => {
    if (minDone && app.ready) show = false;
  });
</script>

{#if show}
  <div class="splash" out:splashOut>
    <div class="mark">
      <div class="glow"></div>
      <div class="slot"><div class="paper"><i></i><i></i><i class="short"></i></div></div>
      <div class="tile">
        <!-- Path sama dengan ikon "printer" di Icon.svelte, dipecah supaya digambar bertahap. -->
        <svg viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round">
          <path class="body" pathLength="1" d="M6 18H4a2 2 0 0 1-2-2v-5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v5a2 2 0 0 1-2 2h-2" />
          <path class="top" pathLength="1" d="M6 9V3h12v6" />
          <path class="tray" pathLength="1" d="M6 14h12v7H6z" />
        </svg>
      </div>
    </div>
    <div class="word">
      <b>PrintBridge</b>
      <small class:on={app.ready}>v{app.version}</small>
    </div>
  </div>
{/if}

<style>
  .splash {
    position: fixed; inset: 0; z-index: 50;
    display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 22px;
    /* Sama dengan warna latar jendela Android (pb_bar) supaya peralihan dari splash sistem mulus. */
    background: var(--side);
  }

  /* margin-bottom: ruang untuk struk yang keluar di bawah logo. */
  .mark { position: relative; width: 104px; height: 104px; margin-bottom: 40px; }

  .tile {
    position: relative; z-index: 2;
    width: 100%; height: 100%; display: grid; place-items: center;
    border-radius: 30px;
    background: linear-gradient(135deg, var(--accent), var(--accent2));
    box-shadow: 0 14px 40px -12px var(--accent-glow);
    animation: tile-in var(--dur-slow) var(--ease-spring) both;
  }
  .tile svg { width: 56px; height: 56px; overflow: visible; }
  .tile path { stroke-dasharray: 1 1; stroke-dashoffset: 1; opacity: 0; animation: draw var(--dur-slow) var(--ease-out) forwards; }
  .tile .body { animation-delay: 200ms; }
  .tile .top { animation-delay: 360ms; }
  .tile .tray { animation-delay: 480ms; }

  /* Cahaya lembut di belakang logo; "bernapas" pelan selama menunggu data termuat. */
  .glow {
    position: absolute; inset: -38px; z-index: 0; border-radius: 50%;
    background: radial-gradient(circle, var(--accent-glow), var(--violet-soft) 45%, transparent 70%);
    opacity: 0;
    animation: glow-in var(--dur-slow) var(--ease-out) 250ms forwards, breathe 2.4s ease-in-out 850ms infinite;
  }

  /* Struk keluar dari bawah logo: kertas digeser dari balik logo di dalam celah ber-overflow. */
  .slot {
    position: absolute; z-index: 1; top: calc(100% - 6px); left: 50%;
    width: 34px; height: 46px; margin-left: -17px; overflow: hidden;
  }
  .paper {
    height: 100%; padding: 12px 6px 0;
    display: flex; flex-direction: column; gap: 5px;
    background: var(--paper);
    clip-path: polygon(0 0, 100% 0, 100% 100%, 83% 92%, 67% 100%, 50% 92%, 33% 100%, 17% 92%, 0 100%);
    transform: translateY(-100%);
    animation: feed var(--dur-slow) var(--ease-out) 720ms forwards;
  }
  .paper i { display: block; height: 2px; border-radius: 1px; background: var(--paper-line); }
  .paper .short { width: 60%; }

  .word {
    display: flex; flex-direction: column; align-items: center; gap: 2px;
    opacity: 0; animation: word-in var(--dur-slow) var(--ease-out) 620ms forwards;
  }
  .word b { font-size: 18px; font-weight: 700; letter-spacing: -0.01em; }
  .word small { font-size: 12px; color: var(--faint); opacity: 0; transition: opacity var(--dur) var(--ease-out); }
  .word small.on { opacity: 1; }

  @keyframes tile-in { from { opacity: 0; transform: scale(0.5); } to { opacity: 1; transform: none; } }
  @keyframes draw { 0% { opacity: 0; } 1% { opacity: 1; } to { opacity: 1; stroke-dashoffset: 0; } }
  @keyframes glow-in { to { opacity: 1; } }
  @keyframes breathe { 0%, 100% { transform: scale(1); } 50% { transform: scale(1.08); } }
  @keyframes feed { to { transform: none; } }
  @keyframes word-in { from { opacity: 0; transform: translateY(8px); } to { opacity: 1; transform: none; } }

  @media (prefers-reduced-motion: reduce) {
    .tile, .tile path, .glow, .paper, .word { animation: none; }
    .tile path { stroke-dashoffset: 0; opacity: 1; }
    .glow, .word { opacity: 1; }
    .paper { transform: none; }
  }
</style>
