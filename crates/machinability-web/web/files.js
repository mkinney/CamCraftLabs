// Which files the page reads, and what it says for the others (CamCraftLabs#330, CamCraftLabs#430).
// Original code. The page reads STEP files and SolidCraft designs; a design is made into STEP in the
// browser first (design-file.js).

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

// What the page says for a file it does not check, as {text}, or null for a STEP file or a design.
// `how` is "Drop", "Choose" or "Link to" (link.js). The size comes from the file's entry, so a file over the limit is never
// read.
export function notChecked(file, how) {
  if (!file) return { text: `That was not a file. ${how} a STEP file (.step or .stp) or a SolidCraft design (.sc or .solidcraft).` };
  if (!isStep(file.name) && !isDesign(file.name)) {
    return { text: `${file.name} is not a STEP file or a SolidCraft design. ${how} a file that ends in .step, .stp, .sc or .solidcraft.` };
  }
  if (tooLarge(file)) return { text: `${file.name} is larger than ${MAX_FILE_MB} MB, the most this page reads. It was not read.` };
  return null;
}
