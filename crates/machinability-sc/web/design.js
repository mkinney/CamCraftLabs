// The shared SolidCraft design reader of the Labs web pages (CamCraftLabs#430), the page's side.
// Original design. A design (.sc or .solidcraft) is made into STEP in the browser by SolidCraft's own
// engine (crates/machinability-sc as WebAssembly); the page then reads that STEP like a dropped one.
// The engine runs in a worker (design-worker.js), so the page stays alive while it works, and a design
// that never ends is stopped. Nothing is uploaded: the worker fetches only the files of this folder.
//
// One copy for every page: the site has it at machinability/design-reader/. A page imports this file
// with import() when a design is dropped, and not before, so a STEP user downloads none of it. Another
// page of the site (moldability, CamCraftLabs#428) imports "../machinability/design-reader/design.js".

// No byte of the engine for this long: the download stands still.
export const QUIET_MS = 60_000;
// A test design takes about a second; a design that takes longer than this is given up.
export const READ_MS = 120_000;

const MB = 1024 * 1024;

// The status line for what the reader does with the design `name` now.
export function progressText(name, p) {
  if (p.phase === "read") return `Making ${name} into STEP with SolidCraft...`;
  const size = p.of ? `: ${Math.floor(p.got / MB)} of ${Math.ceil(p.of / MB)} MB` : "";
  return `Loading the SolidCraft design reader for ${name} (a large file, fetched for the first design)${size}...`;
}

// Gives {toStep(bytes, say)}. toStep resolves, always, to {ok: true, step: Uint8Array} or {ok: false,
// error}; say({phase: "load", got, of}) and say({phase: "read"}) tell how far it is. A newer design
// takes the place of one that is still read. The options are for the tests.
export function createDesignReader({
  makeWorker = () => new Worker(new URL("./design-worker.js", import.meta.url), { type: "module" }),
  quietMs = QUIET_MS,
  readMs = READ_MS,
} = {}) {
  let worker = null;
  let job = null; // {id, done, say, reading, timer}: the design that is read now
  let ids = 0;

  // A stopped worker takes its engine with it; the next design starts a new one.
  const stop = () => {
    worker?.terminate();
    worker = null;
  };
  const finish = (answer) => {
    const j = job;
    job = null;
    clearTimeout(j.timer);
    j.done(answer);
  };
  const limit = (ms, error) => {
    clearTimeout(job.timer);
    job.timer = setTimeout(() => {
      stop();
      finish({ ok: false, error });
    }, ms);
  };
  const loading = () => limit(quietMs, `the design reader did not load (nothing came for ${Math.round(quietMs / 1000)} s); check the connection and drop the design again`);

  function start() {
    const w = makeWorker();
    w.onmessage = ({ data }) => {
      if (w !== worker || !job) return;
      if (data.kind === "load") {
        if (job.reading) return;
        loading();
        job.say({ phase: "load", got: data.got, of: data.of });
        return;
      }
      if (data.id !== job.id) return; // the answer for a design that a newer one replaced
      if (data.kind === "read") {
        job.reading = true;
        limit(readMs, `SolidCraft did not finish this design in ${Math.round(readMs / 1000)} s, so it was stopped`);
        job.say({ phase: "read" });
        return;
      }
      if (data.restart) stop(); // the engine did not load, or stopped on this design
      finish(data.ok ? { ok: true, step: data.step } : { ok: false, error: data.error });
    };
    w.onerror = (e) => {
      if (w !== worker) return;
      stop();
      if (job) finish({ ok: false, error: `the design reader did not start (${e?.message || "its worker did not load"})` });
    };
    return w;
  }

  return {
    toStep(bytes, say = () => {}) {
      if (job) {
        if (job.reading) stop(); // the engine cannot be interrupted in any other way
        finish({ ok: false, error: "a newer design took its place" });
      }
      return new Promise((done) => {
        ids += 1;
        job = { id: ids, done, say, reading: false, timer: 0 };
        loading();
        try {
          worker ??= start();
          worker.postMessage({ id: ids, bytes });
        } catch (e) {
          stop();
          finish({ ok: false, error: `the design reader did not start (${e?.message ?? e})` });
        }
      });
    },
  };
}
