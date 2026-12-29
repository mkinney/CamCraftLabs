// The settings of the moldability page as the options of the checker (src/report.rs Options), and
// the process and material lists. Original code; no page element is named here, so Node tests it.

// An optional number field: "" -> undefined, anything that is no number -> an error.
export function optional(text, what) {
  const t = text.trim();
  if (!t) return undefined;
  const x = Number(t);
  if (!Number.isFinite(x)) throw new Error(`${what}: give a number in mm`);
  return x;
}

// values: the texts of the form fields. An empty field leaves its option out (the default).
export function options(values) {
  const o = { process: values.process, material: values.material, pull: values.pull, stl_unit: values.unit };
  const parting = optional(values.parting, "Parting plane height");
  const texture = optional(values.texture, "Texture depth");
  if (parting !== undefined) o.parting = parting;
  if (texture !== undefined) o.texture_depth = texture;
  if (values.cosmetic?.trim()) o.cosmetic_faces = values.cosmetic.trim();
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

// The line under the count of findings: what was checked, with which settings.
export const summaryText = (check, reader, stl, language) => summaryParts(check, reader, stl, language).map((p) => p.text).join("");

// The same line in pieces, [{text, own}]: `own` is a text of the checker, in the chosen language; the
// others are the page's English (CamCraftLabs#1107). Turkish writes the capital of "i" with its dot, so
// the language decides on a capital.
export function summaryParts(check, reader, stl, language = "en") {
  const size = check.bbox_size.map((x) => x.toFixed(1)).join(" x ");
  const wall = check.nominal_wall === null ? "not measured" : `${check.nominal_wall.toFixed(2)} mm`;
  const kinds = Object.entries(reader.kinds).map(([k, n]) => `${n} ${k}`).join(", ");
  const unit = { 1: "millimetres", 25.4: "inches", 1000: "metres" }[reader.mm_per_unit] ?? `units of ${reader.mm_per_unit} mm`;
  const upper = (s) => s.charAt(0).toLocaleUpperCase(language) + s.slice(1);
  const press = check.press ? `${[check.press.line, ...check.press.notes].map(upper).join(". ")}.` : "";
  const read = stl ? ` Read as ${unit}: an STL file names no unit, so check the size.` : reader.mm_per_unit === 1 ? "" : ` The file is in ${unit}; shown in mm.`;
  const page = (text) => ({ text, own: false });
  const checker = (text) => (text ? [page(" "), { text: text.trim().replace(/ {2,}/g, " "), own: true }] : []);
  return [
    page(`Pull ${check.pull_label}, parting plane at ${check.parting.toFixed(2)} mm, material ${check.material}.`),
    // Why the default plane is not at the part's lowest point (CamCraftLabs#971).
    ...checker(check.parting_note),
    page(` Nominal wall ${wall}. Part size ${size} mm.${read} Faces: ${reader.faces} (${kinds}).`),
    ...checker(press),
  ];
}
