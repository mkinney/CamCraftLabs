// The machine limits that a person types on the page, as the JSON that camcraft-postcheck reads
// (crates/camcraft-postcheck/src/limits.rs). Original code (CamCraftLabs#663). The page has no
// machine numbers of its own: an empty field is a limit that is not checked.

export const AXES = ["x", "y", "z"];
const MAXIMA = [["spindle_max", "Highest spindle speed"], ["feed_max", "Highest feed"]];

// A number typed in a field, null when the field is empty.
function number(text, what) {
  const t = text.trim();
  if (t === "") return null;
  // Digits only: Number() alone would also take "0x10" and "1e3", which are more likely a slip.
  if (!/^[+-]?(\d+\.?\d*|\.\d+)$/.test(t)) throw new Error(`${what}: "${t}" is not a number (write it as 12.5)`);
  const n = Number(t);
  if (!Number.isFinite(n)) throw new Error(`${what}: must be finite`);
  return n;
}

// The tools typed as "1-20, 99", as the list that the checker reads: [[1, 20], 99].
function toolList(text) {
  const what = "Tools in the tool table";
  const parts = text.split(",").map((t) => t.trim());
  if (parts.every((t) => t === "")) return null;
  return parts.map((t) => {
    const m = /^(\d{1,9})(?:\s*-\s*(\d{1,9}))?$/.exec(t);
    if (!m) throw new Error(`${what}: "${t}" is not a tool number or a range (write them as 1-20, 99)`);
    const first = Number(m[1]);
    if (m[2] === undefined) return first;
    const last = Number(m[2]);
    if (first > last) throw new Error(`${what}: in "${t}" the first number must not exceed the second`);
    return [first, last];
  });
}

// `v` holds the text of each field: {units, source, x: [min, max], y, z, spindle_max, feed_max, tools}.
// Returns "" when no limit is given, else the JSON. Throws an Error with a message for the page.
export function limitsJson(v) {
  const out = {};
  for (const axis of AXES) {
    const name = `Travel ${axis.toUpperCase()}`;
    const [min, max] = [number(v[axis][0], `${name} from`), number(v[axis][1], `${name} to`)];
    if (min === null && max === null) continue;
    if (min === null || max === null) throw new Error(`${name}: give both ends`);
    if (min > max) throw new Error(`${name}: the first number must not exceed the second`);
    out[axis] = [min, max];
  }
  for (const [key, name] of MAXIMA) {
    const n = number(v[key], name);
    if (n === null) continue;
    if (n < 0) throw new Error(`${name}: must be nonnegative`);
    out[key] = n;
  }
  const tools = toolList(v.tools ?? "");
  if (tools) out.tools = tools;
  if (Object.keys(out).length === 0) return "";
  return JSON.stringify({ units: v.units, source: v.source.trim() || "typed on this page", ...out });
}

// The limits that `json` (of limitsJson) does not have, in words: the page says what it did not check.
export function notGiven(json) {
  const given = json === "" ? {} : JSON.parse(json);
  const all = [...AXES.map((a) => [a, `travel ${a.toUpperCase()}`]), ...MAXIMA.map(([k, name]) => [k, name.toLowerCase()])];
  return all.filter(([key]) => !(key in given)).map(([, name]) => name);
}

// What the page says about the tool table; `used` is the checker's answer. Null when tools were
// looked up, and when there is neither a table nor a rule for one.
export function tableNote(json, used, title) {
  if (used === "not-given") return "Not checked, because no tool table is typed in: whether each tool is in it.";
  const given = json !== "" && "tools" in JSON.parse(json);
  return used === "no-rule" && given ? `Your tool table was not used: we have no cited rule for it for ${title}.` : null;
}
