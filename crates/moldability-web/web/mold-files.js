// Which files the moldability page reads, and what it says for the others (CamCraftLabs#428).
// Original code. STEP and STL are read here; a SolidCraft design is made into STEP in the browser
// first (CamCraftLabs#430, design-file.js).

import { MAX_FILE_MB, isDesign, isStep } from "./files.js";

export const isStl = (name) => /\.stl$/i.test(name);

// What the page says for a file it does not check, as {text}, or null for one it reads (the form that
// link.js takes too). `how`: "Drop", "Choose" or "Link to". The size comes from the file's entry, so a
// file over the limit is never read.
export function notChecked(file, how) {
  if (!file) return { text: `That was not a file. ${how} a STEP or STL file or a SolidCraft design (.sc or .solidcraft).` };
  if (!isStep(file.name) && !isStl(file.name) && !isDesign(file.name)) {
    return { text: `${file.name} is not a STEP or STL file or a SolidCraft design. ${how} a file that ends in .step, .stp, .stl, .sc or .solidcraft.` };
  }
  if (file.size > MAX_FILE_MB * 1024 * 1024) return { text: `${file.name} is larger than ${MAX_FILE_MB} MB, the most this page reads. It was not read.` };
  return null;
}
