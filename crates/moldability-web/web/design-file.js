// A dropped, chosen or linked SolidCraft design on the moldability page (CamCraftLabs#430). Original code.
// The design reader is the machinability page's folder on the same site: there is one copy, and a
// browser that has fetched it for one page has it for the other. Nothing is uploaded.

import { createToStep } from "./design-step.js";

// After the result of a design: what the plugin does that this page cannot (CamCraftLabs#430).
export const PLUGIN_TIP = "Tip: the Moldability plugin checks the open design in SolidCraft, which keeps its parameters.";

// Gives {ok: true, step} or {ok: false, error}; `say(text)` gets a status line at each step.
export const designToStep = createToStep(() => import("../machinability/design-reader/design.js"));
