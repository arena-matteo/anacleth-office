// A dialog sheet with arbitrary fields (Name Manager, Function Arguments, Data Validation).
// Resolves with the id of the button pressed ("cancel" on Esc). Buttons may keep it open:
// `keep: true` calls `onClick` and stays. The sheet can step aside while the user picks cells
// on the grid (`hide()` / `show()` on the returned handle).

export function el(tag, props = {}, ...kids) {
  const x = Object.assign(document.createElement(tag), props);
  x.append(...kids.filter((k) => k != null));
  return x;
}

/**
 * @param {{title: string, body: HTMLElement, buttons: {id: string, label: string, primary?: boolean, keep?: boolean, left?: boolean, onClick?: Function}[], cls?: string, onOpen?: (h: object) => void}} o
 */
export function sheetDialog({ title, body, buttons, cls = "", onOpen = null }) {
  return new Promise((resolve) => {
    const overlay = el("div", { className: "overlay" });
    const box = el("section", { className: `dialog ${cls}` });
    box.setAttribute("role", "dialog");
    box.setAttribute("aria-modal", "true");
    const row = el("div", { className: "row" });
    const previous = document.activeElement;
    let hidden = false;
    const done = (id) => {
      overlay.remove();
      document.removeEventListener("keydown", onKey, true);
      previous?.focus?.();
      resolve(id);
    };
    const handle = {
      box,
      done,
      hide() {
        hidden = true;
        overlay.style.display = "none";
      },
      show() {
        hidden = false;
        overlay.style.display = "";
      },
      get hidden() {
        return hidden;
      },
    };
    const primary = buttons.find((b) => b.primary);
    function onKey(e) {
      if (hidden || !document.body.contains(overlay)) return;
      // A sheet opened from this one (Modify Style › Font…) takes the keys first
      if ([...document.querySelectorAll(".overlay")].pop() !== overlay) return;
      // A menu opened from the sheet handles its own keys
      if (document.querySelector(".popover")?.contains(e.target)) return;
      if (e.key === "Escape") {
        e.preventDefault();
        e.stopPropagation();
        done("cancel");
      } else if (e.key === "Enter" && primary && !["BUTTON", "TEXTAREA", "SELECT"].includes(e.target.tagName)) {
        e.preventDefault();
        e.stopPropagation();
        click(primary);
      } else {
        e.stopPropagation(); // the editor's shortcuts wait while the sheet is open
      }
    }
    const click = (b) => {
      if (b.onClick && b.onClick(handle) === false) return; // validation failed: stay
      if (!b.keep) done(b.id);
    };
    const left = buttons.filter((b) => b.left);
    const right = buttons.filter((b) => !b.left);
    const make = (b) => {
      const x = el("button", { textContent: b.label, className: b.primary ? "primary" : "" });
      x.addEventListener("click", () => click(b));
      return x;
    };
    row.append(...left.map(make), el("span", { className: "spacer" }), ...right.map(make));
    box.append(el("h2", { textContent: title }), body, row);
    overlay.append(box);
    document.addEventListener("keydown", onKey, true);
    document.body.append(overlay);
    onOpen?.(handle);
    (box.querySelector("input:not([type=checkbox]):not([type=radio]), select, textarea") ?? box.querySelector("button.primary"))?.focus();
  });
}
