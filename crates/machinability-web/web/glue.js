// Glue between JavaScript and machinability_web.wasm (CamCraftLabs#97). Original design; the
// interface is the one in crates/machinability-web/src/abi.rs. Used by the page and by the Node test.
//
// The STEP reader's dependencies link a few host imports (random numbers and clock helpers of
// other crates). The analysis never calls them; each one is given here as a function that throws,
// so a call would show as a clear error and never as a silent wrong answer. One is real: the clock that
// ends a long search for another side (src/clock.rs). A module that traps
// is replaced by a fresh instance before the next file.

import { MAX_FILE_MB } from "./files.js";
import { t } from "./i18n.js";

const encoder = new TextEncoder();
const decoder = new TextDecoder();

const HOST = { "machinability.now_ms": () => performance.now() };

function stubImports(module) {
  const imports = {};
  for (const i of WebAssembly.Module.imports(module)) {
    if (i.kind !== "function") throw new Error(`the module needs a ${i.kind} import ${i.module}.${i.name}`);
    imports[i.module] ??= {};
    imports[i.module][i.name] = HOST[`${i.module}.${i.name}`] ?? (() => {
      throw new Error(`the module called the host function ${i.name}, which this page does not give`);
    });
  }
  return imports;
}

async function compile(source) {
  if (source instanceof Response) {
    // A host with the wrong MIME type for .wasm fails the streaming call; read the bytes then.
    const copy = source.clone();
    try {
      return await WebAssembly.compileStreaming(source);
    } catch {
      return await WebAssembly.compile(await copy.arrayBuffer());
    }
  }
  return await WebAssembly.compile(source);
}

// Starts a module with the interface of src/abi.rs. Gives `call(fn, name, json, bytes)` and
// `text(fn)`, each with the JSON answer of the exported function `fn`. The moldability page
// (CamCraftLabs#428) starts its own module with it.
export async function open(wasmBytesOrResponse) {
  const module = await compile(wasmBytesOrResponse);
  const imports = stubImports(module);
  let x = (await WebAssembly.instantiate(module, imports)).exports;

  // Writes the file name, a JSON text and the file's bytes to the module and calls `fn` on them.
  async function call(fn, name, json, step) {
    const n = encoder.encode(name);
    const o = encoder.encode(JSON.stringify(json));
    const s = step instanceof Uint8Array ? step : new Uint8Array(step);
    try {
      const ptr = x.input_buffer(n.length + o.length + s.length);
      // Over the module's limit: it made no buffer, so there is nowhere to write (CamCraftLabs#379).
      if (!ptr) return { ok: false, error: t("the file is larger than {size} MB", { size: MAX_FILE_MB }) };
      // The memory may have grown while the buffer was made, so the view is taken after.
      const view = new Uint8Array(x.memory.buffer, ptr, n.length + o.length + s.length);
      view.set(n, 0);
      view.set(o, n.length);
      view.set(s, n.length + o.length);
      const len = x[fn](n.length, o.length, s.length);
      return JSON.parse(decoder.decode(new Uint8Array(x.memory.buffer, x.output_ptr(), len)));
    } catch (e) {
      x = (await WebAssembly.instantiate(module, imports)).exports;
      return { ok: false, error: t("the reader stopped on this file ({error})", { error: e.message }) };
    }
  }

  // The answer of a function that takes nothing.
  function text(fn) {
    const len = x[fn]();
    return JSON.parse(decoder.decode(new Uint8Array(x.memory.buffer, x.output_ptr(), len)));
  }
  return { call, text };
}

export async function load(wasmBytesOrResponse) {
  const { call, text } = await open(wasmBytesOrResponse);
  return {
    // Returns {ok, analysis, faces, reader} or {ok: false, error}. `step` is the file's bytes.
    analyze: (name, step, options = {}) => call("analyze", name, options, step),
    // How to rotate a part that cannot be made from the top (CamCraftLabs#1642): {ok, rotate, check,
    // part}, `rotate` null without a hint, `part` the score and verdict with it. It takes several checks of the part, so rotate-worker.js asks.
    rotate: (name, step, options = {}) => call("rotate", name, options, step),
    // "Apply fix" (CamCraftLabs#264). `request` is {rule, options, radius, findings, like, stamp}
    // (src/fixweb.rs). Returns what `analyze` returns for the changed part, with `step` (its
    // text) and `outcome` (the findings gone, kept and new), or {ok: false, error}.
    fix: (name, step, request) => call("fix", name, request, step),
    // The machines of the picker (CamCraftLabs#276): {ok, machines: [{id, maker, model, kind,
    // travel_mm, units, published, source, read, note}]}.
    machines: () => text("machines"),
  };
}
