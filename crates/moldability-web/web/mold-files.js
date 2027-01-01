// Which files the moldability page reads, and what it says for the others (CamCraftLabs#428).
// Original code. STEP and STL are read here; a SolidCraft design is made into STEP in the browser
// first (CamCraftLabs#430, design-file.js).

import { isDesign, isStep, message, tooLargeFor } from "./files.js";
import { mark } from "./i18n.js";

export const isStl = (name) => /\.stl$/i.test(name);

const NO_FILE = {
  Drop: mark("That was not a file. Drop a STEP or STL file or a SolidCraft design (.sc or .solidcraft)."),
  Choose: mark("That was not a file. Choose a STEP or STL file or a SolidCraft design (.sc or .solidcraft)."),
  "Link to": mark("That was not a file. Link to a STEP or STL file or a SolidCraft design (.sc or .solidcraft)."),
};
const OTHER_FILE = {
  Drop: mark("{name} is not a STEP or STL file or a SolidCraft design. Drop a file that ends in .step, .stp, .stl, .sc or .solidcraft."),
  Choose: mark("{name} is not a STEP or STL file or a SolidCraft design. Choose a file that ends in .step, .stp, .stl, .sc or .solidcraft."),
  "Link to": mark("{name} is not a STEP or STL file or a SolidCraft design. Link to a file that ends in .step, .stp, .stl, .sc or .solidcraft."),
};

// What the page says for a file it does not check, as {text}, or null for one it reads (the form that
// link.js takes too). `how`: "Drop", "Choose" or "Link to". The size comes from the file's entry, so a
// file over the limit is never read.
export function notChecked(file, how) {
  if (!file) return message(NO_FILE[how]);
  if (!isStep(file.name) && !isStl(file.name) && !isDesign(file.name)) return message(OTHER_FILE[how], { name: file.name });
  return tooLargeFor(file);
}
