// The machine-first report form of the support page (CamCraftLabs#995): the real REPORT_JS
// with a minimal DOM stub. Provenance: our own test; Node 20+. The lists come from the page's
// own data (RPD), so the test follows the data files. `support/test_report_form.py` runs it;
// the kind filter itself is `supportlib.post_choices`, tested in Python.
// Usage: node support/report_form_test.mjs <file-with-the-page's-report-script>

import { readFileSync } from "node:fs";
import assert from "node:assert/strict";

const code = readFileSync(process.argv[2], "utf8");
const RPD = JSON.parse(code.match(/var RPD=(\{.*\});var OTHER/)[1]);
const OTHER = JSON.parse(code.match(/var OTHER=(".*?");/)[1]);

function makeEl(tag) {
  const el = { tag, value: "", children: [], className: "", href: "", target: "", rel: "",
    set innerHTML(_) { this.children = []; },
    appendChild(c) { this.children.push(c); return c; } };
  let text = "";
  Object.defineProperty(el, "textContent", { get: () => text,
    set: (v) => { text = v; el.children = []; } });  // as the DOM: text replaces the children
  return el;
}
function makeSelect() {
  return { tag: "select", children: [], onchange: null,
    set innerHTML(_) { this.children = []; },
    appendChild(o) { this.children.push(o); return o; },
    get value() { const s = this.children.find(c => c.selected); return s ? s.value : (this.children[0] ? this.children[0].value : ""); },
    set value(v) { for (const c of this.children) c.selected = (c.value === v); } };
}

const els = {};
globalThis.document = { getElementById: (id) => els[id] || null, createElement: (tag) => makeEl(tag) };
els["rp"] = makeEl("div");
els["rp-out"] = makeEl("div");
els["rp-why"] = makeEl("small");
const machineSel = (els["rp-machine"] = makeSelect());
const postSel = (els["rp-post"] = makeSelect());
for (let i = 0; i < 4; i++) els["rp-" + i] = makeEl("input");
els["rp-notes"] = makeEl("textarea");
const go = (els["rp-go"] = makeEl("button"));

// The initial options, as build_page.report_section renders them.
machineSel.appendChild({ value: "", textContent: "Choose your machine", selected: true });
for (const m of RPD.machines) machineSel.appendChild({ value: m[0], textContent: m[0] });
machineSel.appendChild({ value: OTHER, textContent: OTHER });
postSel.appendChild({ value: "", textContent: "Choose your machine first", selected: true });

(0, eval)(code);

const setMachine = (v) => { machineSel.value = v; machineSel.onchange(); };
const postValues = () => postSel.children.map(c => c.value);
const withPost = RPD.machines.find(m => m[1]);       // a machine whose file names its post
const withoutPost = RPD.machines.find(m => !m[1]);   // a machine whose file names none

// Nothing is chosen at the start (CamCraftLabs#995, item 1).
assert.equal(machineSel.value, "");
assert.equal(postSel.children.length, 1);
assert.equal(postSel.children[0].textContent, "Choose your machine first");

// A machine with a post: its post is picked and offered alone, with a Show all posts choice.
setMachine(withPost[0]);
assert.deepEqual(postValues(), ["", withPost[1], "Show all posts"]);
assert.equal(postSel.value, withPost[1]);
assert.match(els["rp-why"].textContent, /names this post/);

// Show all posts: exactly the posts the data offers this machine, and nothing chosen yet.
postSel.value = "Show all posts";
postSel.onchange();
assert.deepEqual(postValues(), ["", ...withPost[3]]);
assert.equal(postSel.value, "");
assert.ok(withPost[3].includes(withPost[1]), "the machine's own post stays offered");
assert.match(els["rp-why"].textContent, /on purpose/);

// A machine with no post in the data: the offered posts, and the page says why.
setMachine(withoutPost[0]);
assert.deepEqual(postValues(), ["", ...withoutPost[3]]);
assert.equal(postSel.value, "");
assert.match(els["rp-why"].textContent, /names no post/);

// "Other (type it)": every post, and the page says why.
setMachine(OTHER);
assert.equal(postValues().length, Object.keys(RPD.posts).length + 1);
assert.equal(postSel.value, "");
assert.match(els["rp-why"].textContent, /not on the list/);

// The link for a machine on the list: the same pre-filled link as before (post, vendor, model, hash).
setMachine(withPost[0]);
postSel.value = withPost[1];
for (const [i, v] of [1.251, 0.757, 0.371, 0.099].entries()) els["rp-" + i].value = String(v);
go.onclick();
let a = els["rp-out"].children.find(c => c.tag === "a");
assert.ok(a, "a link is built");
assert.match(a.href, /issues\/new\?template=support-report\.yml/);
assert.ok(a.href.includes(`post=${encodeURIComponent(withPost[1])}`));
assert.ok(a.href.includes(`vendor=${encodeURIComponent(withPost[0].split(" | ")[0])}`));
assert.ok(a.href.includes(`model=${encodeURIComponent(withPost[0])}`));
assert.ok(a.href.includes(`post_hash=${RPD.posts[withPost[1]]}`));

// The link for "Other (type it)": the post and its hash, no machine fields to pre-fill.
setMachine(OTHER);
postSel.value = withPost[1];
go.onclick();
a = els["rp-out"].children.find(c => c.tag === "a");
assert.ok(a.href.includes(`post=${encodeURIComponent(withPost[1])}`));
assert.ok(!/[?&]vendor=/.test(a.href), "no vendor for a typed machine");
assert.ok(!/[?&]model=/.test(a.href), "no model for a typed machine");
assert.ok(!/[?&]machine_type=/.test(a.href), "no machine type for a typed machine");

// No machine chosen: no link, a plain ask (the old result is replaced).
setMachine("");
go.onclick();
assert.equal(els["rp-out"].children.length, 0);
assert.equal(els["rp-out"].textContent, "Choose your machine and the post you cut with.");

console.log("report form: machine first, posts by machine, Other and the link all behave");
