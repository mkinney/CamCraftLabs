// The material search of machinability web (CamCraftLabs#289). Original code. The list is the
// grouped <select id="material"> of the page (the same groups and order as
// data/machinability/materials.json; tests/page_options.rs checks it). Typing words keeps the
// materials whose name, id, group or other names (data-also) hold every word, so "crs" finds
// cold-rolled 1018 and "delrin" finds acetal. Text is put in the page with textContent only.

import { say, sentences, t, tn } from "./i18n.js";

const words = (text) => text.toLowerCase().split(/[\s,]+/).filter(Boolean);

// True when every word of `query` is in the material's name, id, group or other names (the same
// rule as `machinability materials WORDS` and MCP list_materials), or in its name on the page (`shown`).
export function matches(m, query) {
  const hay = `${m.name} ${m.id} ${m.group} ${(m.also ?? []).join(" ")} ${m.shown ?? ""}`.toLowerCase();
  return words(query).every((w) => hay.includes(w));
}

// The groups [{group, materials: [...]}] with only the materials that match `query`; a group
// with none is left out. The order stays that of the list.
export function filterGroups(groups, query) {
  return groups
    .map((g) => ({ group: g.group, element: g.element, materials: g.materials.filter((m) => matches({ ...m, group: g.group }, query)) }))
    .filter((g) => g.materials.length > 0);
}

// The value to keep after a search: the chosen one when it is still shown, else the first match;
// none ("") when nothing matches, so the caller keeps the old choice.
export function keepValue(groups, chosen) {
  const ids = groups.flatMap((g) => g.materials.map((m) => m.id));
  if (ids.includes(chosen)) return chosen;
  return ids[0] ?? "";
}

// The line under the search box: how many materials match and which one the analysis will use,
// so a search that changes the chosen material says so. Empty when there is no query.
export function infoText(shown, query, chosen) {
  if (!query.trim()) return "";
  if (!shown.length) return t("No material matches; the list shows all of them.");
  const list = shown.flatMap((g) => g.materials);
  const found = list.find((m) => m.id === chosen);
  const count = tn(list.length, "{n} material matches.", "{n} materials match.");
  return sentences(count, found && t("Material: {name}.", { name: found.shown ?? found.name }));
}

// The name of a material on the page, without the "(default)" after the first one.
export const nameOf = (o) => (o.defaultSelected ? o.textContent.replace(/\s*[(（][^()（）]*[)）]$/, "") : o.textContent);

// The groups of a <select> with <optgroup>s: [{group, element, materials: [{id, name, also, option}]}], read
// once, while the page is English. `shown` is the name on the page now (page-text.js).
export function readSelect(select) {
  return [...select.querySelectorAll("optgroup")].map((og) => {
    og.dataset.group = og.label;
    return {
      group: og.label,
      element: og,
      materials: [...og.querySelectorAll("option")].map((o) => ({
        id: o.value,
        name: nameOf(o),
        also: (o.dataset.also ?? "").split(",").map((x) => x.trim()).filter(Boolean),
        option: o,
        get shown() {
          return nameOf(o);
        },
      })),
    };
  });
}

// ui: {find, select, info}. Typing in `find` narrows the list; emptying it brings all back.
export function createMaterialFind(ui) {
  const all = readSelect(ui.select);
  function refill() {
    const shown = filterGroups(all, ui.find.value);
    const keep = keepValue(shown, ui.select.value);
    const groups = shown.length ? shown : all;
    const chosen = keep || ui.select.value;
    const query = ui.find.value;
    say(ui.info, () => infoText(shown, query, chosen));
    // The page's own elements are moved, so that a change of the language reaches the hidden ones too.
    for (const g of groups) g.element.replaceChildren(...g.materials.map((m) => m.option));
    ui.select.replaceChildren(...groups.map((g) => g.element));
    ui.select.value = chosen;
  }
  ui.find.addEventListener("input", refill);
}
