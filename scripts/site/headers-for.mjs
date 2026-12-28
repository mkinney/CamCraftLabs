// The rules of a Cloudflare Pages _headers file, for the local servers of the site's browser tests. Original code.

// The headers for PATH, applied in file order as Pages does: "! Name" takes a header away again.
export function headersFor(text, path) {
  const out = {};
  let on = false;
  for (const line of text.split("\n")) {
    if (!line.trim() || line.startsWith("#")) continue;
    if (!/^\s/.test(line)) on = new RegExp(`^${line.trim().split("*").map((p) => p.replace(/[.+?^${}()|[\]\\]/g, "\\$&")).join(".*")}$`).test(path);
    else if (on && line.trim().startsWith("!")) delete out[line.trim().slice(1).trim().toLowerCase()];
    else if (on) {
      const [name, ...value] = line.trim().split(":");
      const key = name.toLowerCase();
      out[key] = out[key] && key !== "content-type" ? `${out[key]}, ${value.join(":").trim()}` : value.join(":").trim();
    }
  }
  return out;
}
