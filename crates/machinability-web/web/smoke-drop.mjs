// The page-side halves of the drag and drop checks of smoke.mjs (CamCraftLabs#260). Moved out of
// smoke.mjs unchanged, so that file stays near 400 lines. Run in the page with Runtime.evaluate.

// A drop: a real DataTransfer with one File, given as DragEvents to the element of `selector` (they
// bubble to the window as in a browser drag). Returns what the page did at each step.
export const DROP_IN_PAGE = `(selector, name, b64) => {
  const bin = atob(b64);
  const bytes = new Uint8Array(bin.length);
  for (let i = 0; i < bin.length; i += 1) bytes[i] = bin.charCodeAt(i);
  const dt = new DataTransfer();
  dt.items.add(new File([bytes], name));
  const target = document.querySelector(selector);
  const fire = (kind, on = target) => {
    const e = new DragEvent(kind, { dataTransfer: dt, bubbles: true, cancelable: true, composed: true });
    on.dispatchEvent(e);
    return e.defaultPrevented;
  };
  const lit = () => document.body.classList.contains("dragging") && document.getElementById("drop").classList.contains("over");
  const out = { enter: fire("dragenter"), over: fire("dragover"), litWhileOver: lit() };
  out.dropTaken = fire("drop");
  out.litAfterDrop = lit();
  return out;
}`;

// A drop, and what the page shows right after it: `read` is a page expression. Both are one call, so
// the check of the dropped file cannot end in between and show its result (CamCraftLabs#1554).
export const dropAndRead = (read) => `(selector, name, b64) => {
  const drop = (${DROP_IN_PAGE})(selector, name, b64);
  return { drop, after: ${read} };
}`;

// Drag over the page, then over a child of the drop box, then leave the page: the highlight must
// stay on while the pointer is over a child and go off only when the drag leaves the page.
export const LEAVE_IN_PAGE = `(() => {
  const dt = new DataTransfer();
  dt.items.add(new File(["x"], "x.step"));
  const fire = (kind, on) => on.dispatchEvent(new DragEvent(kind, { dataTransfer: dt, bubbles: true, cancelable: true }));
  const lit = () => document.body.classList.contains("dragging");
  const label = document.querySelector("#drop label");
  fire("dragenter", document.body);
  fire("dragenter", label);
  fire("dragleave", document.body);
  const overChild = lit();
  fire("dragleave", label);
  return { overChild, afterLeave: lit() };
})()`;
