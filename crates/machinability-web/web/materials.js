// The material search of machinability web (CamCraftLabs#289). Original code. The list is the
// grouped <select id="material"> of the page (the same groups and order as
// data/machinability/materials.json; tests/page_options.rs checks it). Typing words keeps the
// materials whose name, id, group or other names (data-also) hold every word, so "crs" finds
// cold-rolled 1018 and "delrin" finds acetal. Text is put in the page with textContent only.

const words = (t) => t.toLowerCase().split(/[\s,]+/).filter(Boolean);

// True when every word of `query` is in the material's name, id, group or other names (the same
// rule as `machinability materials WORDS` and MCP list_materials).
export function matches(m, query) {
  const hay = `${m.name} ${m.id} ${m.group} ${(m.also ?? []).join(" ")}`.toLowerCase();
  return words(query).every((w) => hay.includes(w));
}

// The groups [{group, materials: [...]}] with only the materials that match `query`; a group
// with none is left out. The order stays that of the list.
export function filterGroups(groups, query) {
  return groups
    .map((g) => ({ group: g.group, materials: g.materials.filter((m) => matches({ ...m, group: g.group }, query)) }))
    .filter((g) => g.materials.length > 0);
}

// The value to keep after a search: the chosen one when it is still shown, else the first match;
// none ("") when nothing matches, so the caller keeps the old choice.
export function keepValue(groups, chosen) {
  const ids = groups.flatMap((g) => g.materials.map((m) => m.id));
  if (ids.includes(chosen)) return chosen;
  return ids[0] ?? "";
}

// The groups of a <select> with <optgroup>s: [{group, materials: [{id, name, also, text}]}].
export function readSelect(select) {
  return [...select.querySelectorAll("optgroup")].map((og) => ({
    group: og.label,
    materials: [...og.querySelectorAll("option")].map((o) => ({
      id: o.value,
      name: o.textContent.replace(/ \(default\)$/, ""),
      text: o.textContent,
      also: (o.dataset.also ?? "").split(",").map((x) => x.trim()).filter(Boolean),
      selected: o.defaultSelected,
    })),
  }));
}

// ui: {find, select, info}. Typing in `find` narrows the list; emptying it brings all back.
export function createMaterialFind(ui) {
  const all = readSelect(ui.select);
  function refill() {
    const shown = filterGroups(all, ui.find.value);
    const keep = keepValue(shown, ui.select.value);
    if (!shown.length) {
      ui.info.textContent = "No material matches; the list shows all of them.";
    } else {
      ui.info.textContent = ui.find.value.trim() ? `${shown.reduce((n, g) => n + g.materials.length, 0)} materials match.` : "";
    }
    const groups = shown.length ? shown : all;
    const chosen = keep || ui.select.value;
    ui.select.replaceChildren(
      ...groups.map((g) => {
        const og = document.createElement("optgroup");
        og.label = g.group;
        og.append(
          ...g.materials.map((m) => {
            const o = document.createElement("option");
            o.value = m.id;
            o.textContent = m.text;
            if (m.also.length) o.dataset.also = m.also.join(", ");
            o.defaultSelected = m.selected;
            return o;
          }),
        );
        return og;
      }),
    );
    ui.select.value = chosen;
  }
  ui.find.addEventListener("input", refill);
}
