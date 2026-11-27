// Questions to the user on a sheet of card (unsaved changes, lossy files, CSV separator).
// ask() resolves with the id of the pressed button ("cancel" on Esc / click outside), the
// chosen option and the text typed in the optional input field.

/**
 * @param {{title: string, text?: string, buttons: {id: string, label: string, primary?: boolean}[],
 *          choices?: {value: string, label: string}[], input?: {value: string, label?: string}}} opts
 * @returns {Promise<{button: string, choice: string | null, value: string | null}>}
 */
export function ask({ title, text = "", buttons, choices = null, input = null }) {
  return new Promise((resolve) => {
    const overlay = document.createElement("div");
    overlay.className = "overlay";
    const box = document.createElement("section");
    box.className = "card dialog";
    box.setAttribute("role", "dialog");
    box.setAttribute("aria-modal", "true");
    const h = document.createElement("h2");
    h.textContent = title;
    box.append(h);
    for (const para of text.split("\n").filter(Boolean)) {
      const p = document.createElement("p");
      p.textContent = para;
      box.append(p);
    }
    if (choices) {
      const list = document.createElement("div");
      list.className = "choices";
      choices.forEach((c, i) => {
        const label = document.createElement("label");
        label.innerHTML = `<input type="radio" name="choice">`;
        label.firstChild.value = c.value;
        label.firstChild.checked = i === 0;
        label.append(c.label);
        list.append(label);
      });
      box.append(list);
    }
    let field = null;
    if (input) {
      if (input.label) {
        const l = document.createElement("label");
        l.textContent = input.label;
        box.append(l);
      }
      field = document.createElement("input");
      field.type = "text";
      field.value = input.value ?? "";
      field.spellcheck = false;
      field.className = "dialog-input";
      box.append(field);
    }
    const row = document.createElement("div");
    row.className = "row";
    row.innerHTML = `<span class="spacer"></span>`;
    let primary = null;
    const previous = document.activeElement;
    const done = (button) => {
      const choice = box.querySelector("input[name=choice]:checked")?.value ?? null;
      overlay.remove();
      document.removeEventListener("keydown", onKey, true);
      previous?.focus?.();
      resolve({ button, choice, value: field ? field.value : null });
    };
    const onKey = (e) => {
      if (e.key === "Escape") {
        e.preventDefault();
        e.stopPropagation();
        done("cancel");
      } else if (e.key === "Enter" && primary) {
        e.preventDefault();
        e.stopPropagation();
        done(primary);
      } else {
        e.stopPropagation(); // keep editor shortcuts away while the question is open
      }
    };
    for (const b of buttons) {
      const el = document.createElement("button");
      el.textContent = b.label;
      if (b.primary) {
        el.className = "primary";
        primary = b.id;
      }
      el.addEventListener("click", () => done(b.id));
      row.append(el);
    }
    box.append(row);
    overlay.append(box);
    overlay.addEventListener("mousedown", (e) => {
      if (e.target === overlay) done("cancel");
    });
    document.addEventListener("keydown", onKey, true);
    document.body.append(overlay);
    if (field) {
      field.focus();
      field.select();
    } else {
      (row.querySelector(".primary") ?? row.querySelector("button"))?.focus();
    }
  });
}
