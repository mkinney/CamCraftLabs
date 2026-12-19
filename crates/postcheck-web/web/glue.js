// Glue between JavaScript and postcheck_web.wasm (CamCraftLabs#663). Original design; the
// interface is the one in crates/postcheck-web/src/abi.rs. Used by the page and by the Node test.

import { MAX_FILE_MB } from "./files.js";

const encoder = new TextEncoder();
const decoder = new TextDecoder();

async function compile(source) {
  if (!(source instanceof Response)) return WebAssembly.compile(source);
  // A host with the wrong MIME type for .wasm fails the streaming call; read the bytes then.
  const copy = source.clone();
  try {
    return await WebAssembly.compileStreaming(source);
  } catch {
    return WebAssembly.compile(await copy.arrayBuffer());
  }
}

export async function load(wasmBytesOrResponse) {
  const module = await compile(wasmBytesOrResponse);
  let x = (await WebAssembly.instantiate(module, {})).exports;

  function readOutput(len) {
    return JSON.parse(decoder.decode(new Uint8Array(x.memory.buffer, x.output_ptr(), len)));
  }

  return {
    controls() {
      return readOutput(x.controls());
    },
    // `limits` is the JSON of limits.js, or "". Returns {ok: true, ...the report} or
    // {ok: false, error}.
    async check(control, limits, program) {
      const parts = [control, limits, program].map((text) => encoder.encode(text));
      const size = parts.reduce((n, p) => n + p.length, 0);
      try {
        const ptr = x.input_buffer(size);
        // Over the module's limit: it made no buffer, so there is nowhere to write.
        if (!ptr) return { ok: false, error: `the program is larger than ${MAX_FILE_MB} MB` };
        // The memory may have grown while the buffer was made, so the view is taken after.
        const view = new Uint8Array(x.memory.buffer, ptr, size);
        let at = 0;
        for (const p of parts) {
          view.set(p, at);
          at += p.length;
        }
        return readOutput(x.check(...parts.map((p) => p.length)));
      } catch (e) {
        if (!(e instanceof WebAssembly.RuntimeError)) throw e;
        // The module stopped, most likely with no memory left. Its state is not safe to use
        // again: the next check gets a new one.
        x = (await WebAssembly.instantiate(module, {})).exports;
        return { ok: false, error: "the checker stopped: the program may be too large for this browser's memory" };
      }
    },
  };
}
