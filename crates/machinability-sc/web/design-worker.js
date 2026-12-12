// The worker of the shared design reader (CamCraftLabs#430, design.js): loads SolidCraft's engine for
// the first design and makes each design into STEP. Original design.
// In: {id, bytes}. Out: {kind: "load", got, of} while the engine loads; {kind: "read", id} when it
// starts on the design; {kind: "done", id, ok, step | error, restart} at the end. `restart`: this
// worker is of no more use (the engine did not load, or it stopped on the design).

import { loadEngine } from "./engine.js";

let engine = null; // the promise of the engine, made with the first design
let latest = 0;

self.onmessage = async ({ data: { id, bytes } }) => {
  latest = id;
  engine ??= loadEngine({ progress: (got, of) => self.postMessage({ kind: "load", got, of }) });
  let toStep;
  try {
    ({ toStep } = await engine);
  } catch (e) {
    self.postMessage({ kind: "done", id, ok: false, error: `the design reader did not load (${e?.message ?? e})`, restart: true });
    return;
  }
  if (id !== latest) return; // a newer design came while the engine loaded
  self.postMessage({ kind: "read", id });
  const r = toStep(bytes);
  self.postMessage({ kind: "done", id, ...r }, r.ok ? [r.step.buffer] : []);
};
