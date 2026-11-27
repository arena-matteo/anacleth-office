// App glyphs for the launcher and the editor toolbar tile: the app icons (img/, the user's
// designs) where there is one, the original line drawings otherwise.
export const ICON_APPS = ["scribe", "table", "slide"];
export const GLYPHS = {
  scribe: `<img class="app-icon" src="img/scribe.png" alt="">`,
  scribeDrawing: `<svg viewBox="0 0 64 64"><path d="M14 46h30M14 38h22M14 30h26" stroke="currentColor" stroke-width="3" stroke-linecap="round" fill="none" opacity=".55"/><path d="M49 9c-9 2-17 11-21 24l-3 9 7-6c10-6 17-15 17-27Z" fill="currentColor" opacity=".9"/><path d="M28 33l-4 12" stroke="currentColor" stroke-width="2.4" stroke-linecap="round"/></svg>`,
  table: `<img class="app-icon" src="img/table.png" alt="">`,
  tableDrawing: `<svg viewBox="0 0 64 64"><rect x="10" y="12" width="44" height="40" rx="5" fill="none" stroke="currentColor" stroke-width="3"/><path d="M10 24h44M10 36h44M24 12v40M39 12v40" stroke="currentColor" stroke-width="2.4" opacity=".7"/><rect x="24" y="24" width="15" height="12" fill="currentColor" opacity=".4"/></svg>`,
  slide: `<img class="app-icon" src="img/slide.png" alt="">`,
  slideDrawing: `<svg viewBox="0 0 64 64"><rect x="9" y="11" width="46" height="30" rx="4" fill="none" stroke="currentColor" stroke-width="3"/><path d="M32 41v8M22 55l10-6 10 6" stroke="currentColor" stroke-width="3" stroke-linecap="round" fill="none"/><path d="M16 33l9-9 7 6 9-11 7 8" stroke="currentColor" stroke-width="2.6" fill="none" stroke-linejoin="round" opacity=".8"/></svg>`,
};
