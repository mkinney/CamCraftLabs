// Which files the moldability page reads, and what it says for the others (CamCraftLabs#428).
// Original code. STEP and STL are read here; a SolidCraft design gets a pointer to the plugin,
// which checks the open design itself.

import { MAX_FILE_MB, isDesign, isStep } from "./files.js";

export const isStl = (name) => /\.stl$/i.test(name);

export const pluginPointer = (name) =>
  `For a SolidCraft design (${name}), use the Moldability plugin for SolidCraft (see "Install in SolidCraft" below), or export the design as STEP and drop that here.`;

// What the page says for a file it does not check, or null for one it reads. `how`: "Drop" or
// "Choose". The size comes from the file's entry, so a file over the limit is never read.
export function notChecked(file, how) {
  if (!file) return `That was not a file. ${how} a STEP or STL file.`;
  if (isDesign(file.name)) return pluginPointer(file.name);
  if (!isStep(file.name) && !isStl(file.name)) return `${file.name} is not a STEP or STL file. ${how} a file that ends in .step, .stp or .stl.`;
  if (file.size > MAX_FILE_MB * 1024 * 1024) return `${file.name} is larger than ${MAX_FILE_MB} MB, the most this page reads. It was not read.`;
  return null;
}

// The same rule in the form that link.js takes, {text, design} or null (CamCraftLabs#429). This page
// does not read designs, so a linked design gets the pointer and is never downloaded (design: false).
export function linkRule(file, how) {
  const text = notChecked(file, how);
  return text === null ? null : { text, design: false };
}
