// Glue between JavaScript and nclint_web.wasm (CamCraftLabs#27). Original design; the
// interface is the one in crates/nclint-web/src/abi.rs. Used by the page and by the Node test.

import { MAX_FILE_MB } from "./files.js";

const encoder = new TextEncoder();
const decoder = new TextDecoder();

export async function load(wasmBytesOrResponse) {
  const source = wasmBytesOrResponse;
  let instance;
  if (source instanceof Response) {
    // A host with the wrong MIME type for .wasm fails the streaming call; read the bytes then.
    const copy = source.clone();
    try {
      ({ instance } = await WebAssembly.instantiateStreaming(source, {}));
    } catch {
      ({ instance } = await WebAssembly.instantiate(await copy.arrayBuffer(), {}));
    }
  } else {
    ({ instance } = await WebAssembly.instantiate(source, {}));
  }
  const x = instance.exports;

  function readOutput(len) {
    return JSON.parse(decoder.decode(new Uint8Array(x.memory.buffer, x.output_ptr(), len)));
  }

  // Gives the module two texts in one buffer, and reads the answer of `call`.
  function ask(call, first, program) {
    const c = encoder.encode(first);
    const p = encoder.encode(program);
    const ptr = x.input_buffer(c.length + p.length);
    // Over the module's limit: it made no buffer, so there is nowhere to write (CamCraftLabs#379).
    if (!ptr) return { ok: false, error: `the program is larger than ${MAX_FILE_MB} MB` };
    // The memory may have grown while the buffer was made, so the view is taken after.
    const view = new Uint8Array(x.memory.buffer, ptr, c.length + p.length);
    view.set(c, 0);
    view.set(p, c.length);
    return readOutput(call(c.length, p.length));
  }

  return {
    controls() {
      return readOutput(x.controls());
    },
    // The wire EDM machines: [{id, model, control, units, setups}].
    machines() {
      return readOutput(x.machines());
    },
    // Returns {ok, control, title, findings} or {ok: false, error}.
    lint(control, program) {
      return ask(x.lint, control, program);
    },
    // `inputs` is {control, machine, thickness, setup}. Returns {ok, wire, items, summary} or
    // {ok: false, error}.
    taper(inputs, program) {
      return ask(x.taper, JSON.stringify(inputs), program);
    },
  };
}
