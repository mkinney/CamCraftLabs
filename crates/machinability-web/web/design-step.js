// A SolidCraft design made into STEP on a page of the Labs site (CamCraftLabs#430). Original code.
// Shared by the pages that read designs (machinability, moldability): each has a design-file.js that
// names where the one shared design reader (crates/machinability-sc/web/design.js) is from there.

// Gives toStep(name, bytes, say) -> {ok: true, step} or {ok: false, error}, always; `say(text)` gets a
// status line at each step. `load()` imports the reader: it is called with the first design and not
// before, so a person with a STEP file downloads none of it.
export function createToStep(load) {
  let shared = null; // the promise of the reader and its status texts
  return async (name, bytes, say) => {
    shared ??= load().then((m) => ({ reader: m.createDesignReader(), text: m.progressText }));
    let s;
    try {
      s = await shared;
    } catch (e) {
      shared = null; // the next design tries again
      return { ok: false, error: `the design reader did not load (${e.message})` };
    }
    return s.reader.toStep(bytes, (p) => say(s.text(name, p)));
  };
}
