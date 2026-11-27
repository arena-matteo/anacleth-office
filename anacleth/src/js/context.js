// A contextual ribbon tab (shown while something special is edited, such as a header or a
// footer in Scribe): editor.js fills in how it is shown and hidden.
export const contextTab = {
  /** Shows a tab named `label` whose groups come from `build()`, and selects it. */
  show: (_label, _build) => {},
  hide: () => {},
  /** A set of tabs [{label, build}] under `key` (selected at once with `select`). */
  set: (_key, _list, _select = false) => {},
  clear: (_key) => {},
  /** Draws the selected contextual tab again (of `key`, or any). */
  refresh: (_key) => {},
};
