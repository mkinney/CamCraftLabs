// Loads SolidCraft's engine (crates/machinability-sc as WebAssembly) and calls it (CamCraftLabs#255,
// CamCraftLabs#430). Original design. Runs in the worker of design.js, and in Node for the tests.
//
// The module is about 150 MB, and Cloudflare Pages takes no file over 25 MiB. So the build (pack.mjs)
// compresses it with gzip and cuts it into parts; here the parts are fetched one after the other, put
// together (join.js), unpacked and compiled as they come. machinability_sc.js is wasm-bindgen's
// generated glue, parts.js the list of the parts; both are written by the build (build.sh).

import { joined } from "./join.js";
import init, { design_to_step } from "./machinability_sc.js";
import { BYTES, PARTS } from "./parts.js";

// Gives {toStep(bytes)}: {ok: true, step: Uint8Array}, {ok: false, error}, or {ok: false, error,
// restart: true} when the engine stopped (a trap): then it must not be used again.
export async function loadEngine({ get = (url) => fetch(url), progress } = {}) {
  const wasm = joined(PARTS, BYTES, get, progress).pipeThrough(new DecompressionStream("gzip"));
  await init({ module_or_path: new Response(wasm, { headers: { "content-type": "application/wasm" } }) });
  return {
    toStep(bytes) {
      try {
        return { ok: true, step: design_to_step(bytes) };
      } catch (e) {
        // The crate's own errors are strings (src/abi.rs); anything else is the engine that stopped.
        if (typeof e === "string") return { ok: false, error: e };
        return { ok: false, error: `SolidCraft stopped on this design (${e?.message ?? e})`, restart: true };
      }
    },
  };
}
