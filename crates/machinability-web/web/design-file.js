// A dropped or chosen SolidCraft design on this page (CamCraftLabs#430). Original code.
// The shared design reader (crates/machinability-sc/web/design.js) makes the design into STEP in the
// browser; nothing is uploaded. The machining intent that the design keeps (CamCraftLabs#396) goes
// into the page's settings (intent.js), and the design is checked with them.

import { createToStep } from "./design-step.js";
import { mark } from "./i18n.js";

// After the result of a design: what the plugin does that this page cannot (CamCraftLabs#430).
export const PLUGIN_TIP = mark("Tip: the SolidCraft plugin checks the design itself: it keeps the parameters and can apply fixes as real features.");

// After a check that failed: the settings have changed all the same, and the page must say so.
export const INTENT_SET = mark("The settings above are now the design's machining intent.");

// Gives {ok: true, step} or {ok: false, error}; `say(write)` gets a status line at each step, as a function.
export const designToStep = createToStep(() => import("./design-reader/design.js"));
