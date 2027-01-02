// Which files the page reads, and what it says for the others (CamCraftLabs#330, CamCraftLabs#430).
// Original code. The page reads STEP files and SolidCraft designs; a design is made into STEP in the
// browser first (design-file.js).

import { mark, t } from "./i18n.js";

// The extensions of the file input (index.html `accept`).
export const ACCEPT = ".step,.stp,.sc,.solidcraft";

// A STEP file by its name.
export const isStep = (name) => /\.(step|stp)$/i.test(name);

// A SolidCraft design by its file name: the extensions the CLI takes (crates/machinability/src/reader.rs).
export const isDesign = (name) => /\.(sc|solidcraft)$/i.test(name);

// Largest file that the page reads, in MB of 1024 x 1024 bytes (CamCraftLabs#379): the same as
// src/step.rs MAX_STEP_BYTES (tests/input_size.rs compares them). For designs too.
export const MAX_FILE_MB = 64;
const tooLarge = (file) => file.size > MAX_FILE_MB * 1024 * 1024;

// A message as {text}: its text is in the language of the moment that reads it.
export const message = (english, values) => ({
  get text() {
    return t(english, values);
  },
});
export const tooLargeFor = (file) => (tooLarge(file) ? message(mark("{name} is larger than {size} MB, the most this page reads. It was not read."), { name: file.name, size: MAX_FILE_MB }) : null);

// The kinds of face that the reader names (src/surfaces.rs), with their counts: "4 cylinder, 10 plane".
const SURFACES = { plane: mark("plane"), cylinder: mark("cylinder"), cone: mark("cone"), sphere: mark("sphere"), torus: mark("torus"), other: mark("other") };
export const kindsText = (kinds) => Object.entries(kinds).map(([k, n]) => `${n} ${SURFACES[k] ? t(SURFACES[k]) : k}`).join(", ");

const NO_FILE = {
  Drop: mark("That was not a file. Drop a STEP file (.step or .stp) or a SolidCraft design (.sc or .solidcraft)."),
  Choose: mark("That was not a file. Choose a STEP file (.step or .stp) or a SolidCraft design (.sc or .solidcraft)."),
  "Link to": mark("That was not a file. Link to a STEP file (.step or .stp) or a SolidCraft design (.sc or .solidcraft)."),
};
const OTHER_FILE = {
  Drop: mark("{name} is not a STEP file or a SolidCraft design. Drop a file that ends in .step, .stp, .sc or .solidcraft."),
  Choose: mark("{name} is not a STEP file or a SolidCraft design. Choose a file that ends in .step, .stp, .sc or .solidcraft."),
  "Link to": mark("{name} is not a STEP file or a SolidCraft design. Link to a file that ends in .step, .stp, .sc or .solidcraft."),
};

// What the page says for a file it does not check, as {text}, or null for a STEP file or a design.
// `how` is "Drop", "Choose" or "Link to" (link.js). The size comes from the file's entry, so a file over
// the limit is never read.
export function notChecked(file, how) {
  if (!file) return message(NO_FILE[how]);
  if (!isStep(file.name) && !isDesign(file.name)) return message(OTHER_FILE[how], { name: file.name });
  return tooLargeFor(file);
}
