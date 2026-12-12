// Headless-browser check of the file size limit (CamCraftLabs#379), run by smoke.mjs: a file over
// the limit, dropped and chosen, is refused by its size and never read; the program stays, and the
// findings of the check before it are cleared. The file is a small stand-in whose size says 3 GB
// and whose reads are counted. Original code.

import assert from "node:assert/strict";

const IN_PAGE = `(async () => {
  const $ = (id) => document.getElementById(id);
  const shown = () => document.querySelectorAll("#findings li").length;
  const size = Object.getOwnPropertyDescriptor(Blob.prototype, "size");
  const read = Blob.prototype.text;
  let reads = 0;
  Object.defineProperty(Blob.prototype, "size", { configurable: true, get() { return 3 * 1024 ** 3; } });
  Blob.prototype.text = function () { reads += 1; return read.call(this); };
  const out = [];
  try {
    const dt = new DataTransfer();
    dt.items.add(new File(["G1 X1"], "big.nc"));
    $("control").value = "fanuc-0if-mc";
    const program = $("program").value;
    $("file").files = dt.files;
    for (const give of [
      () => $("drop").dispatchEvent(new DragEvent("drop", { dataTransfer: dt, bubbles: true, cancelable: true })),
      () => $("file").dispatchEvent(new Event("change")),
    ]) {
      $("check").click();
      const before = shown();
      give();
      await new Promise((done) => setTimeout(done, 100));
      out.push({ before, after: shown(), reads, same: $("program").value === program, status: $("status").textContent });
    }
  } finally {
    Object.defineProperty(Blob.prototype, "size", size);
    Blob.prototype.text = read;
  }
  return out;
})()`;

// `evaluate(expression)` runs in the page, which holds the seeded program (two findings with
// Fanuc 0i-F). Returns one line for the report.
export async function checkSize(evaluate) {
  const status = "big.nc is larger than 64 MB, the most this page reads. It was not read.";
  const want = { before: 2, after: 0, reads: 0, same: true, status };
  assert.deepEqual(await evaluate(IN_PAGE), [want, want], "a file over the limit, dropped and chosen");
  return "a 3 GB file, dropped and chosen: refused by its size, not read";
}
