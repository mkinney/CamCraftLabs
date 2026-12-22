// Browser check failure regression using the page's real handlers and a minimal DOM.
// Original harness for CamCraftLabs#663; Node's built-in test runner, no dependencies.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";

const nodes = new Map();
function node(id) {
  if (!nodes.has(id)) nodes.set(id, {
    value: "", hidden: false, textContent: "", children: [], handlers: {},
    replaceChildren(...children) { this.children = children; },
    append(...children) { this.children.push(...children); },
    addEventListener(event, handler) { this.handlers[event] = handler; },
  });
  return nodes.get(id);
}
globalThis.document = { getElementById: node };
for (const id of ["x-min", "x-max", "y-min", "y-max", "z-min", "z-max", "spindle-max", "feed-max", "source"]) node(id);
node("program").value = "G0 X1";
node("units").value = "mm";
node("control").value = "linuxcnc";
let failure = true;
globalThis.pageTestChecker = {
  controls: () => [],
  async check() {
    if (failure) throw new RangeError("injected buffer allocation failure");
    return { ok: true, blocks: 0 };
  },
};
globalThis.fetch = async () => ({});
let source = await readFile(new URL("./app.js", import.meta.url), "utf8");
source = source.replace('import { load } from "./glue.js";', 'const load = async () => globalThis.pageTestChecker;');
for (const name of ["files.js", "limits.js"]) source = source.replace(`"./${name}"`, JSON.stringify(new URL(name, import.meta.url).href));
await import(`data:text/javascript;base64,${Buffer.from(source).toString("base64")}`);
// start() completes asynchronously after its fetch and load awaits.
await new Promise((resolve) => setTimeout(resolve, 0));

test("a rejected check clears stale results, reports failure and allows the next check", async () => {
  node("findings").children = ["previous finding"];
  node("coverage").hidden = false;
  await node("check").handlers.click();
  assert.match(node("status").textContent, /Cannot check: injected buffer allocation failure/);
  assert.deepEqual(node("findings").children, []);
  assert.equal(node("coverage").hidden, true);
  failure = false;
  await node("check").handlers.click();
  assert.equal(node("status").textContent, "There is no program to check.");
});

test("a stale rejected check cannot overwrite a newer status", async () => {
  let reject;
  globalThis.pageTestChecker.check = () => new Promise((_, fail) => { reject = fail; });
  const pending = node("check").handlers.click();
  await new Promise((resolve) => setTimeout(resolve, 0));
  node("program").handlers.input();
  reject(new Error("late failure"));
  await pending;
  assert.equal(node("status").textContent, "The program changed. Press Check.");
});

test("non-Error rejection values also produce a failure status", async () => {
  for (const reason of [null, "allocation failed"]) {
    globalThis.pageTestChecker.check = async () => { throw reason; };
    await node("check").handlers.click();
    assert.equal(node("status").textContent, `Cannot check: ${String(reason)}.`);
    assert.equal(node("coverage").hidden, true);
  }
});
