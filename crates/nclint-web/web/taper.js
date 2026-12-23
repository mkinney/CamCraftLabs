// The wire EDM taper check on the page (CamCraftLabs#1086). Shown only for a wire EDM control.
// The machine, the part thickness and the setup come from the user; without all three the
// module answers with a note that the check was skipped. Text is set with textContent only.

const $ = (id) => document.getElementById(id);

let machines = [];

function option(value, text) {
  const o = document.createElement("option");
  o.value = value;
  o.textContent = text;
  return o;
}

function line(className, text) {
  const p = document.createElement("p");
  p.className = className;
  p.textContent = text;
  return p;
}

const picked = () => machines.find((m) => m.id === $("machine").value) ?? null;

// The setups and the length unit of the picked machine. No setup is picked for the user: a wrong
// one would pass a program that the machine cannot cut.
function fillSetups() {
  const m = picked();
  const names = m ? m.setups : [];
  $("setup").replaceChildren(
    option("", "Pick the setup"),
    ...names.map((s) => option(s, s === "standard" ? "standard (the machine as delivered)" : s)),
  );
  $("unit").textContent = m ? m.units : "";
}

// The machines of the control, and those that name no control. True for a wire EDM control.
function fillMachines(control) {
  const own = machines.filter((m) => m.control === control);
  $("wire").hidden = own.length === 0;
  if ($("wire").dataset.control !== control) {
    $("wire").dataset.control = control;
    const other = own.length ? machines.filter((m) => m.control === null) : [];
    $("machine").replaceChildren(
      option("", "Pick the machine"),
      ...[...own, ...other].map((m) => option(m.id, m.model)),
    );
    fillSetups();
  }
  return own.length > 0;
}

function render(i) {
  const li = document.createElement("li");
  li.className = `finding ${i.severity}`;
  const head = document.createElement("div");
  head.className = "head";
  const parts = [["line", i.line ? `Line ${i.line}` : "Program"], ["rule", i.rule], ["sev", i.severity]];
  for (const [name, text] of parts) {
    const s = document.createElement("span");
    s.className = name;
    s.textContent = text;
    head.append(s);
  }
  li.append(head, line("message", i.message));
  if (i.block) {
    const pre = document.createElement("pre");
    pre.className = "block";
    pre.textContent = i.block;
    li.append(pre);
  }
  li.append(line("cite", `Source: ${i.source}`), line("why", `Why it matters: ${i.why}`));
  for (const s of i.suggest) li.append(line("fix", `Fix: ${s.fix} (${s.trade_off}) Not sure it suits your job.`));
  if (i.no_safe_suggestion) li.append(line("fix", `No safe fix: ${i.no_safe_suggestion}`));
  return li;
}

// Checks the program for the control that is picked, and shows the answer. True when there is
// a result that the user must read.
export function runTaper(linter, control, program) {
  const status = $("taper-status");
  const list = $("taper");
  list.replaceChildren();
  status.textContent = "";
  if (!fillMachines(control)) return false;
  const r = linter.taper(
    { control, machine: $("machine").value, thickness: $("thickness").value, setup: $("setup").value },
    program,
  );
  if (!r.ok) {
    status.textContent = `Cannot check the taper: ${r.error}`;
    return true;
  }
  const s = r.summary;
  status.textContent = s ? `${s[0].toUpperCase()}${s.slice(1)}.` : "";
  list.append(...r.items.map(render));
  return r.items.length > 0;
}

// Reads the machine list. `run` is called when an input changes.
export function startTaper(linter, run) {
  machines = linter.machines();
  $("machine").addEventListener("change", () => {
    fillSetups();
    run();
  });
  $("setup").addEventListener("change", run);
  $("thickness").addEventListener("change", run);
}

// Clears the answer, for a program that was not read.
export function clearTaper() {
  $("taper").replaceChildren();
  $("taper-status").textContent = "";
}
