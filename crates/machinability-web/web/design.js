// The SolidCraft design reader of the page (CamCraftLabs#255). Original design. A design (.sc or
// .solidcraft) is made into STEP in this page by SolidCraft's own engine, built as WebAssembly
// (crates/machinability-sc); the STEP then goes to the page's reader like a dropped STEP file. The
// design stays on this computer: the module is a file of this page, and it imports only the clock,
// random numbers and JavaScript's global object (web/test.mjs pins the list).
//
// machinability_sc.js is wasm-bindgen's generated glue for that module (build.sh writes it). The
// module is large, so the page fetches it only when the first design is dropped (app.js).

import init, { design_to_step } from "./machinability_sc.js";

// A SolidCraft design by its file name: the extensions the CLI takes (crates/machinability/src/reader.rs).
export const isDesign = (name) => /\.(sc|solidcraft)$/i.test(name);

// `source` is a fetch Response of machinability_sc_bg.wasm, or its bytes (the Node test).
// Returns {toStep(bytes)}; toStep gives {ok: true, step: Uint8Array} or {ok: false, error}.
export async function loadDesignReader(source) {
  await init({ module_or_path: source });
  // A module that traps cannot be used again (wasm-bindgen keeps one instance), so after a trap
  // every design gets the same message until the page is loaded again.
  let broken = false;
  return {
    toStep(bytes) {
      if (broken) return { ok: false, error: "the design reader stopped on an earlier file; reload the page to read another design" };
      try {
        return { ok: true, step: design_to_step(bytes instanceof Uint8Array ? bytes : new Uint8Array(bytes)) };
      } catch (e) {
        if (e instanceof WebAssembly.RuntimeError) {
          broken = true;
          return { ok: false, error: `the design reader stopped on this file (${e.message}); reload the page to read another design` };
        }
        return { ok: false, error: typeof e === "string" ? e : String(e?.message ?? e) };
      }
    },
  };
}
