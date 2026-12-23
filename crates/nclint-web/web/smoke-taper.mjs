// Headless-browser check of the wire EDM taper check (CamCraftLabs#1086), run by smoke.mjs: the
// inputs show only for a wire EDM control, a 40 deg program on a ROBOFIL 240 is a finding as
// delivered and none with the 45 deg kit, and without the inputs the page says so. Original code.

import assert from "node:assert/strict";

const IN_PAGE = `(() => {
  const $ = (id) => document.getElementById(id);
  const set = (id, value) => {
    $(id).value = value;
    $(id).dispatchEvent(new Event("change"));
  };
  const seen = () => ({
    shown: !$("wire").hidden,
    status: $("taper-status").textContent,
    pointed: $("status").textContent.includes("taper check below"),
    items: [...document.querySelectorAll("#taper li")].map((li) => li.className),
  });
  const before = { control: $("control").value, program: $("program").value };
  const out = {};
  $("program").value = "G92 X0. Y0.\\nG51 T40.\\nG01 X10.\\nG50\\nM02\\n";
  set("control", "fanuc-0if-mc");
  out.mill = seen();
  set("control", "charmilles-wedm");
  out.skipped = seen();
  set("machine", "robofil-240");
  set("thickness", "50");
  out.unit = $("unit").textContent;
  set("setup", "standard");
  out.standard = seen();
  set("setup", [...$("setup").options].map((o) => o.value).find((v) => v.includes("kit")));
  out.kit = seen();
  set("thickness", "thick");
  out.wrong = seen();
  set("control", "sodick-edm");
  out.other = { machine: $("machine").value, items: seen().items };
  $("program").value = before.program;
  set("control", before.control);
  return out;
})()`;

// `evaluate(expression)` runs in the page. Returns one line for the report.
export async function checkTaper(evaluate) {
  const r = await evaluate(IN_PAGE);
  assert.deepEqual(r.mill, { shown: false, status: "", pointed: false, items: [] }, "a mill control has no taper check");
  assert.deepEqual(r.skipped, { shown: true, status: "", pointed: true, items: ["finding note"] }, "no inputs: a note");
  assert.equal(r.unit, "mm");
  assert.deepEqual(r.standard.items, ["finding error"], "40 deg as delivered");
  assert.equal(r.standard.pointed, true, "the status points at the taper finding");
  assert.deepEqual(r.kit.items, [], "40 deg with the kit");
  assert.equal(r.kit.pointed, false);
  assert.match(r.kit.status, /^The largest programmed taper .*`T40\.` on line 2/);
  assert.match(r.wrong.status, /^Cannot check the taper: part thickness `thick`/);
  assert.deepEqual(r.other, { machine: "", items: ["finding note"] }, "a new control clears the machine");
  return "wire EDM taper: 40 deg on a ROBOFIL 240 is a finding as delivered, none with the kit";
}
