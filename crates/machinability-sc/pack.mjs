// Build helper of the design reader (CamCraftLabs#430), called by build.sh. Original code; Node 20 or
// later, no packages.
//   node pack.mjs stamp                              the SHA-256 of everything the engine is built from
//   node pack.mjs pack <module.wasm> <out-dir> [path...]
//       compresses the module with gzip, cuts it into parts that Cloudflare Pages takes (25 MiB a file)
//       and writes engine.<n>.bin and parts.js. Refuses a module that has one of the paths in it: the
//       site's own search for paths of the build machine cannot look into a compressed file.

import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { gzipSync } from "node:zlib";

const HERE = dirname(fileURLToPath(import.meta.url));
// Below the 25 MiB of a Pages file (scripts/site/pages.py MAX_FILE).
export const PART_BYTES = 24 * 1024 * 1024;

// The files the engine is built from; .github/actions/design-reader/action.yml has the same list in
// its cache key (web/design.test.mjs compares them). The scripts of web/ are copied on every build, so they
// are not in it.
export const SOURCES = ["Cargo.toml", "Cargo.lock", "build.sh", "pack.mjs", "src/**"];

export function sourceFiles(here = HERE) {
  return SOURCES.flatMap((s) => {
    if (!s.endsWith("/**")) return [s];
    const dir = s.slice(0, -3);
    return readdirSync(join(here, dir), { recursive: true, withFileTypes: true })
      .filter((e) => e.isFile())
      .map((e) => join(e.parentPath, e.name).slice(join(here, "/").length))
      .sort();
  });
}

export function stamp(here = HERE) {
  const h = createHash("sha256");
  for (const f of sourceFiles(here)) h.update(`${f}\0`).update(readFileSync(join(here, f))).update("\0");
  return h.digest("hex");
}

// The parts of a module and the text of parts.js.
export function pack(wasm, paths = [], partBytes = PART_BYTES) {
  for (const p of paths.filter(Boolean)) {
    if (wasm.includes(p)) throw new Error("a path of the build machine is in the module (RUSTFLAGS --remap-path-prefix)");
  }
  const gz = gzipSync(wasm, { level: 9 });
  const parts = [];
  for (let at = 0; at < gz.length; at += partBytes) parts.push(gz.subarray(at, at + partBytes));
  const list = parts.map((_, i) => `  new URL("./engine.${i}.bin", import.meta.url),\n`).join("");
  const js =
    "// Written by crates/machinability-sc/pack.mjs: the parts of the gzip-compressed engine, in order.\n" +
    `export const BYTES = ${gz.length};\nexport const PARTS = [\n${list}];\n`;
  return { parts, js };
}

function main([cmd, ...args]) {
  if (cmd === "stamp" && args.length === 0) {
    console.log(stamp());
  } else if (cmd === "pack" && args.length >= 2) {
    const [module, out, ...paths] = args;
    const wasm = readFileSync(module);
    const { parts, js } = pack(wasm, paths);
    mkdirSync(out, { recursive: true });
    parts.forEach((p, i) => writeFileSync(join(out, `engine.${i}.bin`), p));
    writeFileSync(join(out, "parts.js"), js);
    console.log(`engine: ${wasm.length} bytes, ${parts.reduce((n, p) => n + p.length, 0)} in ${parts.length} gzip part(s)`);
  } else {
    console.error("usage: node pack.mjs stamp | node pack.mjs pack <module.wasm> <out-dir> [path...]");
    process.exitCode = 2;
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) main(process.argv.slice(2));
