// The machine picker of machinability web (CamCraftLabs#276). Original code. The user picks the
// maker, then the model, or types words that find it ("770" finds the Tormach 770s). Picking one
// fills "Machine travel", which stays editable; "None" empties it again unless the user changed it.
// The list is data/machinability/machines.json, given by the WebAssembly module. Text is put in
// the page with textContent only.

import { mark, say, sentences, t } from "./i18n.js";

export const MM_PER_INCH = 25.4;

// 13.25, 7.5, 14: at most 2 decimals, no trailing zeros.
export const short = (x) => String(Number(x.toFixed(2)));

const words = (t) => t.toLowerCase().split(/[\s,]+/).filter(Boolean);

// True when every word of `query` is in the maker, model or id (the same rule as the CLI).
export function matches(m, query) {
  const hay = `${m.maker} ${m.model} ${m.id}`.toLowerCase();
  return words(query).every((w) => hay.includes(w));
}

// The makers, in the order of the list.
export const makers = (list) => [...new Set(list.map((m) => m.maker))];

// The machines of `maker` ("" for any) that match `query`.
export const choices = (list, maker, query) => list.filter((m) => (!maker || m.maker === maker) && matches(m, query));

// "355.6 x 190.5 x 336.55 mm (14 x 7.5 x 13.25 in)"
export function travelText(m) {
  const mm = m.travel_mm.map(short).join(" x ");
  const inch = m.travel_mm.map((x) => short(x / MM_PER_INCH)).join(" x ");
  return `${mm} mm (${inch} in)`;
}

// The value for the travel field: "355.6, 190.5, 336.55".
export const travelField = (m) => m.travel_mm.map(short).join(", ");

// The names of the coolant choices (CamCraftLabs#290), as the page's Coolant list.
export const COOLANT_NAMES = { flood: mark("flood"), mist: mark("mist"), air: mark("air blast only"), none: mark("none (dry)") };
const KINDS = { mill: mark("mill"), router: mark("router") };
const named = (names, word) => (names[word] ? t(names[word]) : word);

// The coolant setting after a pick: the machine's when its data names one, else the current
// choice (CamCraftLabs#290: "filled from the machine picker when the machine data says").
export const coolantAfterPick = (m, current) => (m && m.coolant ? m.coolant : current);

// What the page says about a picked machine: its travel, the maker's figures and the source, and
// its coolant when the data names one.
export function about(m) {
  return sentences(
    t("{machine} ({kind}): {travel}. The maker gives {published}. Source: {source}, read {date}.", {
      machine: `${m.maker} ${m.model}`, kind: named(KINDS, m.kind), travel: travelText(m), published: m.published, source: m.source, date: m.read,
    }),
    m.note && t("Note: {note}.", { note: m.note }),
    m.coolant && t("Coolant: {coolant} ({source}).", { coolant: named(COOLANT_NAMES, m.coolant), source: m.coolant_source ?? t("machine data") }),
  );
}

function option(value, text) {
  const o = document.createElement("option");
  o.value = value;
  o.textContent = text;
  return o;
}

// ui: {find, maker, machine, info, travel, coolant?} elements; list: the machines.
export function createPicker(ui, list) {
  const byId = new Map(list.map((m) => [m.id, m]));
  let filled = null; // the travel text that the last pick put in the field

  ui.maker.append(...makers(list).map((name) => option(name, name)));

  // The model list for the maker and the words; the picked machine stays when it is still in it.
  function refill() {
    const keep = ui.machine.value;
    const found = choices(list, ui.maker.value, ui.find.value);
    const none = option("", "");
    say(none, () => (found.length ? t("None: type the travel below") : t("No machine matches; type the travel below")));
    ui.machine.replaceChildren(none, ...found.map((m) => option(m.id, ui.maker.value ? m.model : `${m.maker} ${m.model}`)));
    ui.machine.value = found.some((m) => m.id === keep) ? keep : "";
    ui.machine.dataset.count = String(found.length);
    if (ui.machine.value !== keep) pick();
  }

  function pick() {
    const m = byId.get(ui.machine.value);
    if (m) {
      filled = travelField(m);
      ui.travel.value = filled;
      if (ui.coolant) ui.coolant.value = coolantAfterPick(m, ui.coolant.value);
      say(ui.info, () => about(m));
    } else {
      if (filled !== null && ui.travel.value === filled) ui.travel.value = "";
      filled = null;
      say(ui.info, "");
    }
  }

  ui.find.addEventListener("input", refill);
  ui.maker.addEventListener("change", refill);
  ui.machine.addEventListener("change", pick);
  // A travel typed by hand is no longer the picked machine's.
  ui.travel.addEventListener("input", () => {
    if (filled === null || ui.travel.value === filled) return;
    filled = null;
    ui.machine.value = "";
    say(ui.info, () => t("Machine travel typed by hand."));
  });
  refill();
}
