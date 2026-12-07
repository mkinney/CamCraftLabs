// Glue between JavaScript and nclint_web.wasm (CamCraftLabs#27). Original design; the
// interface is the one in crates/nclint-web/src/abi.rs. Used by the page and by the Node test.

const encoder = new TextEncoder();
const decoder = new TextDecoder();

export async function load(wasmBytesOrResponse) {
  const source = wasmBytesOrResponse;
  const { instance } =
    source instanceof Response
      ? await WebAssembly.instantiateStreaming(source, {})
      : await WebAssembly.instantiate(source, {});
  const x = instance.exports;

  function readOutput(len) {
    return JSON.parse(decoder.decode(new Uint8Array(x.memory.buffer, x.output_ptr(), len)));
  }

  return {
    controls() {
      return readOutput(x.controls());
    },
    // Returns {ok, control, title, findings} or {ok: false, error}.
    lint(control, program) {
      const c = encoder.encode(control);
      const p = encoder.encode(program);
      const ptr = x.input_buffer(c.length + p.length);
      // The memory may have grown while the buffer was made, so the view is taken after.
      const view = new Uint8Array(x.memory.buffer, ptr, c.length + p.length);
      view.set(c, 0);
      view.set(p, c.length);
      return readOutput(x.lint(c.length, p.length));
    },
  };
}
