// A dropped or chosen SolidCraft design on this page (CamCraftLabs#430). Original code.
// The shared design reader (crates/machinability-sc/web/design.js) makes the design into STEP in the
// browser; nothing is uploaded. It is fetched with the first design and not before, so a STEP user
// downloads none of it. The machining intent that the design keeps (CamCraftLabs#396) goes into the
// page's settings (intent.js), and the design is checked with them.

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
