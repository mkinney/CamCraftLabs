// The outcome of "Apply fix" where its button is (CamCraftLabs#334): the box under a card's fix
// buttons, or under "Round all sharp inside corners", says that the fix runs, why it was refused
// with a button to try again with a radius that fits, and a done fix leaves a card in the list
// with the result and the download link. The page scrolls to the box and focuses it. Original
// code; text is put in the page with textContent only.

import { speak } from "./bidi.js";

function el(tag, className, text) {
  const e = document.createElement(tag);
  if (className) e.className = className;
  if (text !== undefined && text !== null) e.textContent = text;
  return e;
}

// An empty outcome box: a live region that can take the focus.
export function outcomeBox() {
  const box = el("div", "fix-outcome");
  box.setAttribute("role", "status");
  box.tabIndex = -1;
  box.hidden = true;
  return box;
}

// The fixes of a card that the page does not make, as text (list.js `fixTexts`): the SolidCraft
// plugin makes them as undoable edits. `rounds`: the page has a round button for this card.
export function fixTextBox(texts, rounds) {
  const box = el("div", "fix-text");
  const ul = el("ul", "fix");
  for (const t of texts) ul.append(el("li", "", t));
  const here = rounds
    ? "The page only rounds sharp inside corners; relieve them in SolidCraft or with the command line."
    : "The page changes only sharp inside corners itself; change this one in SolidCraft or your CAD.";
  // The page's own English beside texts of the checker (CamCraftLabs#1106).
  const own = (text) => speak(el("p", "", text), "en");
  box.append(own("Apply fix in SolidCraft (the Machinability plugin's buttons for this finding):"), ul, own(here));
  return box;
}

// Shows `box`, scrolls it into the window and focuses it.
export function reveal(box) {
  box.hidden = false;
  box.scrollIntoView({ block: "nearest" });
  box.focus({ preventScroll: true });
}

export function showBusy(box, text) {
  box.className = "fix-outcome busy";
  box.replaceChildren(el("p", "", text));
  box.hidden = false;
}

// A refused fix (fixtext.js `refusal`): the reason, the next step and, when a smaller radius
// fits, "Try again with R..." that calls `retry(radius)`.
export function showRefusal(box, info, retry) {
  box.className = "fix-outcome refused";
  box.replaceChildren(el("p", "reason", info.text), el("p", "next", info.next));
  if (info.retry !== null) {
    const b = el("button", "retry", `Try again with R${info.retry}`);
    b.type = "button";
    b.addEventListener("click", (e) => {
      e.stopPropagation();
      retry(info.retry);
    });
    box.append(b);
  }
  reveal(box);
}

// The card a done fix leaves in the list, in the place of the card whose button was pressed:
// "Fixed: <title>", the result line, the check after it, the findings gone, still there and new
// (`lines`: the <li> of the Apply fix section, copied) and a download link.
export function doneCard(title, line, summary, lines, href, name) {
  const li = el("li", "finding fixed");
  li.dataset.places = "0";
  const head = el("p", "what title");
  head.append(el("strong", "", `Fixed: ${title}`));
  const box = el("div", "fix-outcome done");
  box.setAttribute("role", "status");
  box.tabIndex = -1;
  const ul = el("ul", "fix-lines");
  for (const l of lines) ul.append(l.cloneNode(true));
  const link = el("a", "download", `Download changed STEP (${name})`);
  link.href = href;
  link.download = name;
  const p = el("p");
  p.append(link);
  box.append(el("p", "line", line), el("p", "", summary), ul, p);
  li.append(head, box);
  return { li, box };
}
