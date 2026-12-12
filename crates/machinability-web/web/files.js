// Which files the page reads, and what it says for the others (CamCraftLabs#330). Original code.
// The page reads STEP files only. A SolidCraft design gets a pointer to the SolidCraft plugin, not
// an error: the plugin rates the design itself, with its parameters, and makes fixes as features.

// A STEP file by its name, the same extensions as the file input accepts (accept=".step,.stp").
export const isStep = (name) => /\.(step|stp)$/i.test(name);

// A SolidCraft design by its file name: the extensions the CLI takes (crates/machinability/src/reader.rs).
export const isDesign = (name) => /\.(sc|solidcraft)$/i.test(name);

// The one sentence for a dropped or chosen design: the same words as the hint under the drop box.
export const pluginPointer = (name) =>
  `For a SolidCraft design (${name}), use the SolidCraft plugin: it keeps the parameters and can apply fixes as real features.`;

// Largest file that the page reads, in MB of 1024 x 1024 bytes (CamCraftLabs#379): the same as
// src/step.rs MAX_STEP_BYTES (tests/input_size.rs compares them).
export const MAX_FILE_MB = 64;
const tooLarge = (file) => file.size > MAX_FILE_MB * 1024 * 1024;

// What the page says for a file it does not check, or null for a STEP file. `how` is "Drop" or
// "Choose". Gives {text, design}: design is true for a design whose machining intent the page then
// reads. The size comes from the file's entry, so a file over the limit is never read.
export function notChecked(file, how) {
  if (!file) return { text: `That was not a file. ${how} a STEP file (.step or .stp).`, design: false };
  if (isStep(file.name)) {
    if (!tooLarge(file)) return null;
    return { text: `${file.name} is larger than ${MAX_FILE_MB} MB, the most this page reads. It was not read.`, design: false };
  }
  if (isDesign(file.name)) {
    if (!tooLarge(file)) return { text: pluginPointer(file.name), design: true };
    return { text: `${pluginPointer(file.name)} It is larger than ${MAX_FILE_MB} MB, so its machining intent was not read.`, design: false };
  }
  return { text: `${file.name} is not a STEP file. ${how} a file that ends in .step or .stp.`, design: false };
}
