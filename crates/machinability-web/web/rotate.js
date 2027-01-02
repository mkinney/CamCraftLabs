// How to rotate a part that cannot be made from the top (CamCraftLabs#1642). The first result stands
// at once, with a line that the other sides are tried; a worker (rotate-worker.js) asks the checker for
// them, so the page stays alive. That line then becomes the hint, or says that no way up helps or that
// the search failed. The hint is the first line of the result, with a button that checks the part with that side
// up and, after it, one that goes back. Only the check is rotated: the part, the 3D view and the setting
// stay as they are. Original code; the words are the checker's (rotate.rs), none are made here.

const STOPS = ["will_fail", "unsafe"];
const isTop = (opts) => (opts?.directions ?? "top") === "top";

// The other sides are asked for only when the check was from the top and the part cannot be made so. Not with a
// face that could not be read (CamCraftLabs#1630): nobody knows then what a tool reaches.
export const wanted = (r, opts) => isTop(opts) && !r.analysis.unread?.length &&r.analysis.report.findings.some((f) => STOPS.includes(f.severity));

// Asks the checker in a worker of its own: ask(name, bytes, options) gives {ok, rotate, check, part} or
// {ok: false, error}. A newer question, and stop(), end the one that still runs; that one never answers.
export function createAsker(makeWorker = () => new Worker(new URL("./rotate-worker.js", import.meta.url), { type: "module" })) {
  let worker = null;
  const stop = () => {
    worker?.terminate();
    worker = null;
  };
  const ask = (name, bytes, options) =>
    new Promise((done) => {
      stop();
      const w = makeWorker();
      worker = w;
      const finish = (answer) => {
        if (w !== worker) return;
        stop();
        done(answer);
      };
      w.onmessage = ({ data }) => finish(data);
      w.onerror = (e) => finish({ ok: false, error: e?.message || "the worker did not start" });
      w.postMessage({ name, bytes, options });
    });
  return { ask, stop };
}

// box: the element above the score; asker: createAsker(); again(): runs the check again.
export function createRotate(doc, box, asker, again) {
  let to = null; // the directions of the side that the check is rotated to, or null
  let at = null; // the same for the result on the page
  const make = (tag, text) => {
    const e = doc.createElement(tag);
    e.textContent = text;
    return e;
  };
  // The button goes to the side `directions`; null: back to the top.
  const button = (text, directions) => {
    const b = make("button", text);
    b.type = "button";
    b.addEventListener("click", () => {
      to = directions;
      again();
    });
    return b;
  };
  const fill = (...parts) => {
    box.replaceChildren(...parts);
    box.hidden = parts.length === 0;
  };
  const clear = () => {
    asker.stop();
    fill();
  };
  return {
    clear,
    // Another part starts from the top.
    reset() {
      to = at = null;
      clear();
    },
    // A check that was refused: the result before it stays on the page, with its side.
    stay() {
      to = at;
    },
    // The options of a run: the setting's own, or the side that the button chose. A setting other
    // than "from the top only" wins.
    options(opts) {
      if (!isTop(opts)) to = null;
      return to ? { ...opts, directions: to } : opts;
    },
    // After a result: the way back, or the hint when it comes. gone(list) lists the findings without
    // those in `list`: at once all of them, and with a hint without those that the
    // rotated part does not have, by their number in the report. score(part): the score and the verdict with
    // what the hint found (CamCraftLabs#1644).
    async show(file, r, opts, gone, score) {
      clear();
      at = to;
      gone([]);
      if (to) {
        fill(make("strong", r.rotated.now), " ", button(r.rotated.back, null));
        return;
      }
      if (!wanted(r, opts)) return;
      fill(make("p", r.rotated.trying));
      const { ok, rotate, check, part } = await asker.ask(file.name, file.bytes, opts);
      if (!ok || !rotate) {
        fill(make("p", ok ? r.rotated.none : r.rotated.failed));
        return;
      }
      if (part) score(part);
      const parts = [make("strong", rotate.text)];
      if (rotate.directions) parts.push(" ", button(check, rotate.directions));
      if (rotate.gone_text) parts.push(make("p", rotate.gone_text));
      fill(...parts);
      if (rotate.gone.length) gone(rotate.gone);
    },
  };
}
