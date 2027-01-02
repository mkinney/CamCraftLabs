// The settings of the moldability page as the options of the checker (src/report.rs Options), and
// the process and material lists. Original code; no page element is named here, so Node tests it.

import { kindsText } from "./files.js";
import { Told, capital, mark, sentences, t } from "./i18n.js";

// An optional number field: "" -> undefined, anything that is no number -> an error with the text `wrong`.
export function optional(text, wrong) {
  const typed = text.trim();
  if (!typed) return undefined;
  const x = Number(typed);
  if (!Number.isFinite(x)) throw new Told(wrong);
  return x;
}

// The face ids of an optional field, as the checker reads them (mold::settings::parse_faces). Refused here, so
// that the message names the field of the page (CamCraftLabs#1703).
export function faceIds(text, wrong) {
  const typed = text?.trim();
  if (!typed) return undefined;
  if (!typed.split(",").every((id) => /^[Ff]*\+?[0-9]+$/.test(id.trim()))) throw new Told(wrong);
  return typed;
}

// values: the texts of the form fields. An empty field leaves its option out (the default).
export function options(values) {
  const o = { process: values.process, material: values.material, pull: values.pull, stl_unit: values.unit };
  const parting = optional(values.parting, mark("Parting plane height: give a number in mm"));
  const texture = optional(values.texture, mark("Texture depth: give a number in mm"));
  if (parting !== undefined) o.parting = parting;
  if (texture !== undefined) o.texture_depth = texture;
  const cosmetic = faceIds(values.cosmetic, mark("Cosmetic (show) faces: give face numbers, like F3,F7 or 3,7"));
  if (cosmetic) o.cosmetic_faces = cosmetic;
  // A press is for injection molding only (CamCraftLabs#972).
  if (values.machine && values.process === "injection") o.machine = values.machine;
  // English is the checker's default (CamCraftLabs#1107).
  if (values.language && values.language !== "en") o.language = values.language;
  return o;
}

// The materials of a process from the module's answer, and the one to select: the one chosen before
// when the process takes it, else the default plastic, else the first.
export function materialsOf(choices, process, before) {
  const list = choices.processes.find((p) => p.id === process)?.materials ?? [];
  const has = (id) => list.some((m) => m.id === id);
  const selected = has(before) ? before : has(choices.default_material) ? choices.default_material : (list[0]?.id ?? "");
  return { list, selected };
}

// The unit of the file, where the page must say it: an STL file names none, and a STEP file in another
// unit than mm is shown in mm.
const READ_AS = {
  1: mark("Read as millimetres: an STL file names no unit, so check the size."),
  25.4: mark("Read as inches: an STL file names no unit, so check the size."),
};
const SHOWN_IN_MM = { 25.4: mark("The file is in inches; shown in mm."), 1000: mark("The file is in metres; shown in mm.") };
function unitText(mm, stl) {
  if (stl) return READ_AS[mm] ? t(READ_AS[mm]) : t("Read as units of {size} mm: an STL file names no unit, so check the size.", { size: mm });
  if (mm === 1) return "";
  return SHOWN_IN_MM[mm] ? t(SHOWN_IN_MM[mm]) : t("The file is in units of {size} mm; shown in mm.", { size: mm });
}

// The line under the count of findings: what was checked, with which settings.
export function summaryText(check, reader, stl) {
  const tidy = (text) => (text ? text.trim().replace(/ {2,}/g, " ") : "");
  const press = check.press ? [check.press.line, ...check.press.notes].map((x) => t("{text}.", { text: capital(x) })) : [];
  return sentences(
    t("Pull {pull}, parting plane at {height} mm, material {material}.", { pull: check.pull_label, height: check.parting.toFixed(2), material: check.material }),
    // Why the default plane is not at the part's lowest point (CamCraftLabs#971).
    tidy(check.parting_note),
    check.nominal_wall === null ? t("Nominal wall not measured.") : t("Nominal wall {wall} mm.", { wall: check.nominal_wall.toFixed(2) }),
    t("Part size {size} mm.", { size: check.bbox_size.map((x) => x.toFixed(1)).join(" x ") }),
    unitText(reader.mm_per_unit, stl),
    t("Faces: {n} ({kinds}).", { n: reader.faces, kinds: kindsText(reader.kinds) }),
    ...press.map(tidy),
  );
}
