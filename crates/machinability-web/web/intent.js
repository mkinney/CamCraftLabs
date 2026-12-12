// The machining intent of a SolidCraft design, read on the page from a dropped .sc (CamCraftLabs#396).
// Original code. The SolidCraft plugin keeps the intent in the design (material, machine, finish,
// smallest tool, stock; docs/machinability-plugin.md, "Machining intent"). The page still checks
// STEP files only (CamCraftLabs#330): from a design it takes just these fields into its settings,
// so the design's STEP export is checked as the plugin rates the design.
// A design file is a zip container (SolidCraft docs/design-container.md: entries stored or Deflate,
// no ZIP64); a plugin's main document is plugins/<plugin id>/data.json in it (SolidCraft
// docs/plugins.md, "Design storage"). Only that one entry is read; nothing is fetched or sent.

export const DATA_PATH = "plugins/machinability/data.json";
// SolidCraft keeps a plugin's main document to at most 16 MiB (docs/plugins.md, "Design storage").
const MAX_BYTES = 16 * 1024 * 1024;
const LOCAL = 0x04034b50;
const CENTRAL = 0x02014b50;
const END = 0x06054b50;

// The plugin's machines (crates/machinability-plugin/src/intent.rs MACHINES), with its words.
export const MACHINES = {
  "3axis": "3-axis",
  "6": "3-axis, part flipped to six sides",
  "3+2": "3+2",
  "4axis-a": "4-axis, rotary A",
  "4axis-a-reclamp": "4-axis, rotary A, re-clamped",
  "4axis-b": "4-axis, rotary B",
  "4axis-b-reclamp": "4-axis, rotary B, re-clamped",
};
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

// The intent's fields checked, as the plugin keeps them: the intent, or a reason it does not read.
export function checkIntent(i) {
  if (typeof i !== "object" || i === null || Array.isArray(i)) return { error: "it is not an object" };
  if (typeof i.material !== "string" || !i.material) return { error: "it names no material" };
  if (!Object.hasOwn(MACHINES, i.machine)) return { error: `machine "${i.machine}" is not one of ${Object.keys(MACHINES).join(", ")}` };
  if (!positive(i.finish_ra, 50)) return { error: "its finish is not an Ra in µm" };
  if (!positive(i.tool_diameter, 200)) return { error: "its smallest tool is not a diameter in mm" };
  const stock = i.stock ?? null;
  if (stock !== null && !(Array.isArray(stock) && stock.length === 3 && stock.every((x) => positive(x, 100000)))) {
    return { error: "its stock is not three sizes in mm" };
  }
  return { intent: { material: i.material, machine: i.machine, finish_ra: i.finish_ra, tool_diameter: i.tool_diameter, stock } };
}

// The intent a design keeps: {intent} (null when it keeps none, or the file is no design
// container), or {intent: null, error} when its intent is there but does not read.
export async function readIntent(bytes) {
  if (!(bytes.length >= 4 && u32(bytes, 0) === LOCAL)) return { intent: null };
  const e = zipEntry(bytes, DATA_PATH);
  if (!e) return { intent: null };
  if (e.size > MAX_BYTES) return { intent: null, error: "the plugin's data is larger than 16 MiB" };
  let raw;
  try {
    if (e.method === 0) raw = e.data;
    else if (e.method === 8) raw = await inflate(e.data);
    else return { intent: null, error: `its compression (${e.method}) is not one SolidCraft writes` };
  } catch {
    return { intent: null, error: "the plugin's data does not unpack" };
  }
  let doc;
  try {
    doc = JSON.parse(new TextDecoder().decode(raw));
  } catch {
    return { intent: null, error: "the plugin's data is not JSON" };
  }
  if (doc?.intent === undefined || doc?.intent === null) return { intent: null };
  const r = checkIntent(doc.intent);
  return r.intent ? r : { intent: null, error: r.error };
}

// The page's settings for an intent: the values of its controls.
export function pageSettings(i) {
  const four = /^4axis-([ab])(-reclamp)?$/.exec(i.machine);
  return {
    directions: four ? "4axis" : i.machine === "3axis" ? "top" : i.machine,
    rotary: four ? four[1] : "a",
    reclamp: Boolean(four?.[2]),
    material: i.material,
    finish: Math.abs(i.finish_ra - STANDARD_RA) < 1e-9 ? "standard" : String(i.finish_ra),
    radius: String(i.tool_diameter / 2),
    stock: i.stock ? i.stock.join(", ") : "",
  };
}

// The sentence after the plugin pointer: what the settings now are, and what to do next.
// `materialName` is the material's name on the page (its id when the page does not list it).
export function intentNote(i, materialName) {
  const stock = i.stock ? `stock ${i.stock.join(" x ")} mm` : "no stock size";
  return `Its machining intent is now in the settings below: ${materialName}, ${MACHINES[i.machine]}, Ra ${i.finish_ra} µm, ${i.tool_diameter} mm smallest tool (radius ${i.tool_diameter / 2} mm), ${stock}. Drop its STEP export to check it with them.`;
}
