// The worker of rotate.js (CamCraftLabs#1642): it tries the other sides of a part with a checker of its
// own, so that the page stays alive. One question, one answer; the page ends it. Original code.

import { load } from "./glue.js";

self.onmessage = async ({ data: { name, bytes, options } }) => {
  try {
    const reader = await load(await fetch("machinability_web.wasm", { cache: "no-cache" }));
    self.postMessage(await reader.rotate(name, bytes, options));
  } catch (e) {
    self.postMessage({ ok: false, error: e.message });
  }
};
