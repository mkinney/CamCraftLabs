// The machining intent of a SolidCraft design, read on the page from a dropped .sc (CamCraftLabs#396).
// Original code. The SolidCraft plugin keeps the intent in the design (material, machine, finish,
// smallest tool, stock; docs/machinability-plugin.md, "Machining intent"). The page takes these fields
// into its settings before it checks the design (CamCraftLabs#430), so it rates the design as the
// plugin does.
// A design file is a zip container (SolidCraft docs/design-container.md: entries stored or Deflate,
// no ZIP64); a plugin's main document is plugins/<plugin id>/data.json in it (SolidCraft
// docs/plugins.md, "Design storage"). Only that one entry is read; nothing is fetched or sent.

import { mark, sentences, t } from "./i18n.js";
import { nameOf } from "./materials.js";

export const DATA_PATH = "plugins/machinability/data.json";
// SolidCraft keeps a plugin's main document to at most 16 MiB (docs/plugins.md, "Design storage").
const MAX_BYTES = 16 * 1024 * 1024;
const LOCAL = 0x04034b50;
const CENTRAL = 0x02014b50;
const END = 0x06054b50;

// The plugin's machines (crates/machinability-plugin/src/intent.rs MACHINES), with its words.
export const MACHINES = {
  "3axis": mark("3-axis mill, from the top only"),
  "6": mark("3-axis mill, the part turned to any of its six sides"),
  "3+2": mark("3+2: the six sides and the 45 degree directions"),
  "4axis": mark("4-axis indexer around X (A axis)"),
  "4axis-b": mark("4-axis indexer around Y (B axis)"),
};
// The intent's fields (intent.rs FIELDS, docs/schemas/machinability-plugin/intent.schema.json),
// each optional: a field the design leaves out stays the page's setting.
export const FIELDS = ["material", "machine", "finish_ra", "tool_min_diameter", "stock", "hardened", "square_fit"];
// The standard finish, Ra 3.2 µm: the page's "standard" choice.
const STANDARD_RA = 3.2;

const u16 = (b, i) => b[i] | (b[i + 1] << 8);
const u32 = (b, i) => (b[i] | (b[i + 1] << 8) | (b[i + 2] << 16) | (b[i + 3] << 24)) >>> 0;

// The entry `name` of the zip `bytes` (a Uint8Array), found through the central directory:
// {method, size, data} with `data` its bytes as stored, or null when the zip has no such entry or
// does not read.
export function zipEntry(bytes, name) {
  let end = -1;
  // The end record is 22 bytes, then a comment of at most 65535.
  for (let i = bytes.length - 22; i >= 0 && i >= bytes.length - 22 - 65535; i -= 1) {
    if (u32(bytes, i) === END) {
      end = i;
      break;
    }
  }
  if (end < 0) return null;
  const want = new TextEncoder().encode(name);
  let at = u32(bytes, end + 16);
  for (let k = 0, n = u16(bytes, end + 10); k < n; k += 1) {
    if (at + 46 > bytes.length || u32(bytes, at) !== CENTRAL) return null;
    const len = u16(bytes, at + 28);
    const own = bytes.subarray(at + 46, at + 46 + len);
    if (own.length === want.length && own.every((c, i) => c === want[i])) {
      const local = u32(bytes, at + 42);
      if (local + 30 > bytes.length || u32(bytes, local) !== LOCAL) return null;
      const start = local + 30 + u16(bytes, local + 26) + u16(bytes, local + 28);
      const packed = u32(bytes, at + 20);
      if (start + packed > bytes.length) return null;
      return { method: u16(bytes, at + 10), size: u32(bytes, at + 24), data: bytes.subarray(start, start + packed) };
    }
    at += 46 + len + u16(bytes, at + 30) + u16(bytes, at + 32);
  }
  return null;
}

async function inflate(data) {
  const stream = new Blob([data]).stream().pipeThrough(new DecompressionStream("deflate-raw"));
  return new Uint8Array(await new Response(stream).arrayBuffer());
}

const positive = (x, max) => typeof x === "number" && Number.isFinite(x) && x > 0 && x <= max;

// An answer with its error in the language of the moment that reads it.
const wrong = (english, values, more = {}) => ({
  ...more,
  get error() {
    return t(english, values);
  },
});
const unread = (english, values) => wrong(english, values, { intent: null });

// The intent's fields checked, as the plugin keeps them (only the fields it sets): the intent,
// or a reason it does not read.
export function checkIntent(i) {
  if (typeof i !== "object" || i === null || Array.isArray(i)) return wrong(mark("it is not an object"));
  const extra = Object.keys(i).find((k) => !FIELDS.includes(k));
  if (extra !== undefined) return wrong(mark('"{field}" is not an intent field'), { field: extra });
  const has = (k) => i[k] !== undefined && i[k] !== null;
  if (has("material") && (typeof i.material !== "string" || !i.material.trim())) return wrong(mark("its material is not a name"));
  if (has("machine") && !Object.hasOwn(MACHINES, i.machine)) return wrong(mark('machine "{machine}" is not one of {list}'), { machine: i.machine, list: Object.keys(MACHINES).join(", ") });
  if (has("finish_ra") && !positive(i.finish_ra, 50)) return wrong(mark("its finish is not an Ra in µm"));
  if (has("tool_min_diameter") && !positive(i.tool_min_diameter, 200)) return wrong(mark("its smallest tool is not a diameter in mm"));
  if (has("stock") && !(Array.isArray(i.stock) && i.stock.length === 3 && i.stock.every((x) => positive(x, 100000)))) {
    return wrong(mark("its stock is not three sizes in mm"));
  }
  for (const k of ["hardened", "square_fit"]) {
    if (has(k) && typeof i[k] !== "boolean") return wrong(mark("its {field} is not true or false"), { field: k });
  }
  return { intent: Object.fromEntries(FIELDS.filter(has).map((k) => [k, i[k]])) };
}

// The intent a design keeps: {intent} (null when it keeps none, or the file is no design
// container), or {intent: null, error} when its intent is there but does not read.
export async function readIntent(bytes) {
  if (!(bytes.length >= 4 && u32(bytes, 0) === LOCAL)) return { intent: null };
  const e = zipEntry(bytes, DATA_PATH);
  if (!e) return { intent: null };
  if (e.size > MAX_BYTES) return unread(mark("the plugin's data is larger than 16 MiB"));
  let raw;
  try {
    if (e.method === 0) raw = e.data;
    else if (e.method === 8) raw = await inflate(e.data);
    else return unread(mark("its compression ({method}) is not one SolidCraft writes"), { method: e.method });
  } catch {
    return unread(mark("the plugin's data does not unpack"));
  }
  let doc;
  try {
    doc = JSON.parse(new TextDecoder().decode(raw));
  } catch {
    return unread(mark("the plugin's data is not JSON"));
  }
  if (doc?.intent === undefined || doc?.intent === null) return { intent: null };
  const r = checkIntent(doc.intent);
  if (!r.intent) return Object.defineProperty(r, "intent", { value: null, enumerable: true });
  // An empty intent is none, as in the plugin (intent.rs `stored`).
  return Object.keys(r.intent).length ? r : { intent: null };
}

// The page's settings for an intent: the values of its controls, only for the fields it sets.
// The plugin's 4-axis machines turn without re-clamping (directions "4axis" and "4axis-b").
export function pageSettings(i) {
  const s = {};
  if (i.machine !== undefined) {
    const four = i.machine === "4axis" || i.machine === "4axis-b";
    s.directions = four ? "4axis" : i.machine === "3axis" ? "top" : i.machine;
    if (four) {
      s.rotary = i.machine === "4axis-b" ? "b" : "a";
      s.reclamp = false;
    }
  }
  if (i.material !== undefined) s.material = i.material.trim();
  if (i.finish_ra !== undefined) s.finish = Math.abs(i.finish_ra - STANDARD_RA) < 1e-9 ? "standard" : String(i.finish_ra);
  if (i.tool_min_diameter !== undefined) s.radius = String(i.tool_min_diameter / 2);
  if (i.stock !== undefined) s.stock = i.stock.join(", ");
  if (i.hardened !== undefined) s.hardened = i.hardened;
  if (i.square_fit !== undefined) s.squareFit = i.square_fit ? "yes" : "no";
  return s;
}

// The sentence after the result of a design: what the settings now are, and that they were used.
// `materialName` is the material's name on the page (its id when the page does not list it).
export function intentNote(i, materialName) {
  const parts = [];
  if (i.material !== undefined) parts.push(materialName);
  if (i.machine !== undefined) parts.push(t(MACHINES[i.machine]));
  if (i.finish_ra !== undefined) parts.push(`Ra ${i.finish_ra} µm`);
  if (i.tool_min_diameter !== undefined) parts.push(t("{d} mm smallest tool (radius {r} mm)", { d: i.tool_min_diameter, r: i.tool_min_diameter / 2 }));
  if (i.stock !== undefined) parts.push(t("stock {size} mm", { size: i.stock.join(" x ") }));
  if (i.hardened !== undefined) parts.push(i.hardened ? t("hardened after machining") : t("not hardened"));
  if (i.square_fit !== undefined) parts.push(i.square_fit ? t("something square goes into its pockets") : t("nothing square goes into its pockets"));
  return t("It was checked with its machining intent, now in the settings above: {list}.", { list: parts.join(", ") });
}

// Puts the machining intent of a design (the answer of readIntent) into the page's settings and gives
// what writes the sentence for the status, "" when the design keeps none (CamCraftLabs#396, CamCraftLabs#430).
// Only the fields that the intent sets change; a material or finish that this page does not list
// stays as it was. `get(id)` gives the page's control of that id; `showRotary()` shows or hides the
// rotary settings.
export function applyIntent(r, get, showRotary) {
  if (!r.intent) return () => (r.error ? t("Its machining intent does not read ({error}); the settings are as they were.", { error: r.error }) : "");
  const s = pageSettings(r.intent);
  if (s.directions !== undefined) {
    get("directions").value = s.directions;
    showRotary();
  }
  if (s.rotary !== undefined) get("rotary").value = s.rotary;
  if (s.reclamp !== undefined) get("reclamp").checked = s.reclamp;
  if (s.material !== undefined) {
    get("material-find").value = "";
    get("material-find").dispatchEvent(new Event("input"));
  }
  const kept = [];
  for (const [id, value, none] of [["material", s.material, mark('this page has no material "{value}", so it stays as it was')], ["finish", s.finish, mark('this page has no finish "{value}", so it stays as it was')]]) {
    if (value === undefined) continue;
    const before = get(id).value;
    get(id).value = value;
    if (get(id).value !== value) {
      get(id).value = before;
      kept.push(() => t(none, { value }));
    }
  }
  if (s.radius !== undefined) get("radius").value = s.radius;
  if (s.stock !== undefined) get("stock").value = s.stock;
  if (s.hardened !== undefined) get("hardened").checked = s.hardened;
  if (s.squareFit !== undefined) get("square-fit").value = s.squareFit;
  const chosen = get("material").value === s.material ? get("material").selectedOptions[0] : null;
  return () => sentences(intentNote(r.intent, chosen ? nameOf(chosen) : s.material), kept.length && `(${kept.map((write) => write()).join("; ")})`);
}
