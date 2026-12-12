// The parts of the design reader's engine as one stream (CamCraftLabs#430, engine.js). Original design.
// A part that does not come, or a total that is not the built one, is an error of the stream.

// `get(url)` gives a Response; `progress(got, bytes)` is called for each piece that came.
export function joined(parts, bytes, get, progress = () => {}) {
  let next = 0;
  let reader = null;
  let got = 0;
  return new ReadableStream({
    async pull(out) {
      for (;;) {
        if (!reader) {
          if (next === parts.length) {
            if (got !== bytes) throw new Error(`the file is ${got} bytes, not ${bytes}`);
            out.close();
            return;
          }
          const r = await get(parts[next]);
          next += 1;
          if (!r.ok) throw new Error(`part ${next} of ${parts.length}: HTTP ${r.status}`);
          reader = r.body.getReader();
        }
        const { done, value } = await reader.read();
        if (!done) {
          got += value.length;
          progress(got, bytes);
          out.enqueue(value);
          return;
        }
        reader = null;
      }
    },
  });
}
