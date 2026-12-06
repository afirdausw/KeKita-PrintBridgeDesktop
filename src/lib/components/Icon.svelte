<script lang="ts" module>
  // Ikon garis 24x24. Tambah ikon baru cukup di sini.
  export const ICONS = {
    dashboard: "M3 3h7v9H3zM14 3h7v5h-7zM14 12h7v9h-7zM3 16h7v5H3z",
    printer: "M6 9V3h12v6M6 18H4a2 2 0 0 1-2-2v-5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v5a2 2 0 0 1-2 2h-2M6 14h12v7H6z",
    receipt: "M4 4h16v16l-3-2-3 2-3-2-3 2-4 2zM8 9h8M8 13h5",
    server: "M3 4h18v7H3zM3 13h18v7H3zM7 7.5h.01M7 16.5h.01",
    logs: "M5 4h14v16H5zM9 9h6M9 13h6M9 17h3",
    help: "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM9.5 9.5a2.5 2.5 0 1 1 3.5 2.3c-.7.4-1 .9-1 1.7M12 17h.01",
    copy: "M9 9h11v11H9zM5 15V6a2 2 0 0 1 2-2h9",
    check: "M5 12.5l4.5 4.5L19 7.5",
    refresh: "M20 12a8 8 0 1 1-2.3-5.6M20 4v5h-5",
    minimize: "M5 12h14",
    maximize: "M5 5h14v14H5z",
    close: "M6 6l12 12M18 6L6 18",
    virtual: "M4 4h16v16l-3-2-3 2-3-2-3 2-4 2z",
    bluetooth: "M7 8l10 8-5 4V4l5 4L7 16",
    usb: "M12 3v12M8 7l4-4 4 4M5 21h14",
    serial: "M4 8h16v8H4zM8 12h.01M12 12h.01M16 12h.01M9 16v3M15 16v3",
    lan: "M3 12h18M12 3a14 14 0 0 1 0 18M12 3a14 14 0 0 0 0 18M12 3a9 9 0 1 0 0 18",
    plus: "M12 5v14M5 12h14",
    download: "M12 4v11M7 10l5 5 5-5M5 20h14",
    folder: "M3 6h6l2 2h10v11H3z",
    upload: "M12 16V5M7 10l5-5 5 5M5 20h14",
    image: "M4 5h16v14H4zM8.5 10a1.5 1.5 0 1 0 0-3 1.5 1.5 0 0 0 0 3zM20 15l-5-5-9 9",
    power: "M12 3v9M6.6 6.6a7.5 7.5 0 1 0 10.8 0",
    github: "M9 19c-4 1.3-4-2-6-2.5M15 21v-3.4a3 3 0 0 0-.8-2.3c2.8-.3 5.8-1.4 5.8-6.2a4.8 4.8 0 0 0-1.3-3.3 4.5 4.5 0 0 0-.1-3.3s-1.1-.3-3.4 1.3a11.7 11.7 0 0 0-6.2 0C6.7 2.2 5.6 2.5 5.6 2.5a4.5 4.5 0 0 0-.1 3.3 4.8 4.8 0 0 0-1.3 3.3c0 4.8 3 5.9 5.8 6.2a3 3 0 0 0-.8 2.3V21",
    trash: "M4 7h16M10 11v6M14 11v6M6 7l1 13h10l1-13M9 7V4h6v3",
    text: "M4 6h16M4 12h16M4 18h10",
    menu: "M4 7h16M4 12h16M4 17h16",
    cloud: "M7 18h10a4 4 0 0 0 .6-7.95A6 6 0 0 0 6.1 9.6 4.2 4.2 0 0 0 7 18z",
    key: "M14.5 3a6.5 6.5 0 1 1-5.9 9.2L3 17.8V21h3.2v-2h2v-2h2l1.1-1.1A6.5 6.5 0 0 1 14.5 3zM16.5 7.5h.01",
  } as const;
  export type IconName = keyof typeof ICONS;
</script>

<script lang="ts">
  let { name, size = 18 }: { name: IconName; size?: number } = $props();
</script>

<svg viewBox="0 0 24 24" width={size} height={size} aria-hidden="true"><path d={ICONS[name]} /></svg>

<style>
  svg {
    flex: none;
    stroke: currentColor;
    fill: none;
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
</style>
