// Glue between JavaScript and formulas_web.wasm (CamCraftLabs#88). Original design; the
// interface is the one in crates/formulas-web/src/abi.rs. Used by the page and by the Node test.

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

  return {
    calculators() {
      return readOutput(x.calculators());
    },
    // values: an object of numbers by symbol. Returns {ok, id, results} or {ok: false, error}.
    compute(id, values) {
      const i = encoder.encode(id);
      const v = encoder.encode(JSON.stringify(values));
      const ptr = x.input_buffer(i.length + v.length);
      // The memory may have grown while the buffer was made, so the view is taken after.
      const view = new Uint8Array(x.memory.buffer, ptr, i.length + v.length);
      view.set(i, 0);
      view.set(v, i.length);
      return readOutput(x.compute(i.length, v.length));
    },
  };
}
