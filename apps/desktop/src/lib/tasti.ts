// Copyright (c) 2026 Andrea Re - info@digitare.net
// Autore: Andrea Re @ 2026 - info@digitare.net

/** Vero su macOS. */
export const mac = /Mac/i.test(navigator.userAgent);

/** Scorciatoia con Ctrl (⌘ su macOS), per i suggerimenti dei pulsanti. */
export const ctrl = (tasto: string) => (mac ? `⌘${tasto}` : `Ctrl+${tasto}`);

/** Scorciatoia con Alt (⌥ su macOS). */
export const alt = (tasto: string) => (mac ? `⌥${tasto}` : `Alt+${tasto}`);
