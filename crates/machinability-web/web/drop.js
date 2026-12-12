// Drag and drop on the whole page (CamCraftLabs#260), shared by the machinability and the moldability
// page. Original code. The window takes every drag that carries files, so a file dropped anywhere
// is checked and the browser does not open it. "dragenter" and "dragleave" also fire for each child
// element under the pointer, so a count says when the drag has left the page.

// box: the drop box, lit with the page while a file is over it; take(file): the dropped file.
export function dropAnywhere(box, take) {
  const hasFiles = (e) => [...(e.dataTransfer?.types ?? [])].includes("Files");
  let depth = 0;
  function dragging(on) {
    document.body.classList.toggle("dragging", on);
    box.classList.toggle("over", on);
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
    take(e.dataTransfer.files[0]);
  });
}
