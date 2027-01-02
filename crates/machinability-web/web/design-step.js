// A SolidCraft design made into STEP on a page of the Labs site (CamCraftLabs#430). Original code.
// Shared by the pages that read designs (machinability, moldability): each has a design-file.js that
// names where the one shared design reader (crates/machinability-sc/web/design.js) is from there.

import { Told, t } from "./i18n.js";

// The reader's own texts, each in the language of the moment that shows it.
const later = (english, values) => new Told(english, values);

// Gives toStep(name, bytes, say) -> {ok: true, step} or {ok: false, error}, always; `error` is a text or a
// Told, and `say(write)` gets a status line at each step, as a function that gives its text. `load()` imports the reader: it is called with the first design and not
// before, so a person with a STEP file downloads none of it.
export function createToStep(load) {
  let shared = null; // the promise of the reader and its status texts
  return async (name, bytes, say) => {
    shared ??= load().then((m) => ({ reader: m.createDesignReader({ t: later }), text: m.progressText }));
    let s;
    try {
      s = await shared;
    } catch (e) {
      shared = null; // the next design tries again
      return { ok: false, error: later("the design reader did not load ({error})", { error: e.message }) };
    }
    return s.reader.toStep(bytes, (p) => say(() => s.text(name, p, t)));
  };
}
