// A dropped or chosen SolidCraft design on this page (CamCraftLabs#430). Original code.
// The shared design reader (crates/machinability-sc/web/design.js) makes the design into STEP in the
// browser; nothing is uploaded. It is fetched with the first design and not before, so a STEP user
// downloads none of it. The machining intent that the design keeps (CamCraftLabs#396) goes into the
// page's settings, and the design is checked with them.

import { intentNote, pageSettings } from "./intent.js";

// After the result of a design: what the plugin does that this page cannot (CamCraftLabs#430).
export const PLUGIN_TIP = "Tip: the SolidCraft plugin checks the design itself: it keeps the parameters and can apply fixes as real features.";

// After a check that failed: the settings have changed all the same, and the page must say so.
export const INTENT_SET = "The settings above are now the design's machining intent.";

let shared = null; // the promise of the design reader module and its reader

// Gives {ok: true, step} or {ok: false, error}; `say(text)` gets a status line at each step.
export async function designToStep(name, bytes, say) {
  shared ??= import("./design-reader/design.js").then((m) => ({ reader: m.createDesignReader(), text: m.progressText }));
  let s;
  try {
    s = await shared;
  } catch (e) {
    shared = null; // the next design tries again
    return { ok: false, error: `the design reader did not load (${e.message})` };
  }
  return s.reader.toStep(bytes, (p) => say(s.text(name, p)));
}

// Puts the machining intent of a design (the answer of intent.js readIntent) into the settings and
// gives the sentence for the status, "" when the design keeps none. Only the fields that the intent
// sets change; a material or finish that this page does not list stays as it was. `$` finds an
// element by its id; `showRotary()` shows or hides the 4-axis settings.
export function applyIntent(r, $, showRotary) {
  if (!r.intent) return r.error ? `Its machining intent does not read (${r.error}); the settings are as they were.` : "";
  const s = pageSettings(r.intent);
  if (s.directions !== undefined) {
    $("directions").value = s.directions;
    showRotary();
  }
  if (s.rotary !== undefined) $("rotary").value = s.rotary;
  if (s.reclamp !== undefined) $("reclamp").checked = s.reclamp;
  if (s.material !== undefined) {
    $("material-find").value = "";
    $("material-find").dispatchEvent(new Event("input"));
  }
  const kept = [];
  for (const [id, value] of [["material", s.material], ["finish", s.finish]]) {
    if (value === undefined) continue;
    const before = $(id).value;
    $(id).value = value;
    if ($(id).value !== value) {
      $(id).value = before;
      kept.push(`this page has no ${id} "${value}", so it stays as it was`);
    }
  }
  if (s.radius !== undefined) $("radius").value = s.radius;
  if (s.stock !== undefined) $("stock").value = s.stock;
  const name = $("material").value === s.material ? $("material").selectedOptions[0].textContent.replace(/ \(default\)$/, "") : s.material;
  return `${intentNote(r.intent, name)}${kept.length ? ` (${kept.join("; ")})` : ""}`;
}
