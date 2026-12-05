/**
 * True only inside the Tauri webview. `pnpm dev` runs the same UI in a plain
 * browser, where Tauri APIs and the native audio engine are unavailable.
 */
export const isTauri =
  typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window
