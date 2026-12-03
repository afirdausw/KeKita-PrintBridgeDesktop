import { cubicOut, backOut } from "svelte/easing";
import type { TransitionConfig } from "svelte/transition";

/** Sumbu & arah perpindahan halaman: 1 = ke bawah di sidebar, -1 = ke atas. */
export interface PageParams {
  dir?: number;
  delay?: number;
}

const reduced = () =>
  typeof matchMedia !== "undefined" && matchMedia("(prefers-reduced-motion: reduce)").matches;

/** Halaman masuk: geser halus searah navigasi + sedikit blur & skala. */
export function pageIn(_node: Element, { dir = 1, delay = 70 }: PageParams = {}): TransitionConfig {
  if (reduced()) return { duration: 0 };
  return {
    delay,
    duration: 340,
    easing: cubicOut,
    css: (t, u) =>
      `opacity:${t};transform:translateY(${u * dir * 16}px) scale(${0.99 + 0.01 * t});filter:blur(${u * 3}px)`,
  };
}

/** Halaman keluar: cepat, berlawanan arah, supaya tidak menumpuk dengan halaman baru. */
export function pageOut(_node: Element, { dir = 1 }: PageParams = {}): TransitionConfig {
  if (reduced()) return { duration: 0 };
  return {
    duration: 140,
    easing: cubicOut,
    css: (t, u) => `opacity:${t};transform:translateY(${-u * dir * 8}px)`,
  };
}

/** Kotak dialog: membesar dari 94% dengan sedikit pantulan. */
export function pop(_node: Element, { duration = 280 } = {}): TransitionConfig {
  if (reduced()) return { duration: 0 };
  return {
    duration,
    easing: backOut,
    css: (t, u) => `opacity:${Math.min(1, t * 1.6)};transform:translateY(${u * 10}px) scale(${0.94 + 0.06 * t})`,
  };
}
