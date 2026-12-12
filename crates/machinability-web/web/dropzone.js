// Drag and drop on the whole page (CamCraftLabs#260): the window takes every drag that carries
// files, so a file dropped anywhere is checked and the browser does not open it. Original code.
// "dragenter" and "dragleave" also fire for each child element under the pointer, so a count says
// when the drag has left the page. `dropEl` is the page's drop target; `onFile(file)` checks it.
// The moldability page (CamCraftLabs#428) uses it as it is.

export function createDropzone(dropEl, onFile) {
  const hasFiles = (e) => [...(e.dataTransfer?.types ?? [])].includes("Files");
  let depth = 0;
  function dragging(on) {
    document.body.classList.toggle("dragging", on);
    dropEl.classList.toggle("over", on);
    if (!on) depth = 0;
  }
  window.addEventListener("dragenter", (e) => {
    if (!hasFiles(e)) return;
    e.preventDefault();
    depth += 1;
    dragging(true);
  });
  window.addEventListener("dragover", (e) => {
    if (!hasFiles(e)) return;
    e.preventDefault();
    e.dataTransfer.dropEffect = "copy";
    dragging(true);
  });
  window.addEventListener("dragleave", (e) => {
    if (!hasFiles(e)) return;
    depth -= 1;
    if (depth <= 0) dragging(false);
  });
  window.addEventListener("drop", (e) => {
    if (!hasFiles(e)) return;
    e.preventDefault();
    dragging(false);
    onFile(e.dataTransfer.files[0]);
  });
}
