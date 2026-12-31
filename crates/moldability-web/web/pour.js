// The advice for a first pour in sand or a metal mold, after the findings (CamCraftLabs#1406, part B):
// the safety lines, then the steps in the order of work, one line each; a click opens the reason and
// the sources. The texts are the checker's, in its language, put in with textContent only.

import { speak } from "./bidi.js";

function element(tag, text, ...children) {
  const e = document.createElement(tag);
  if (text) e.textContent = text;
  e.append(...children);
  return e;
}

function source({ name, url }) {
  if (!url) return element("li", name);
  const a = element("a", name);
  a.href = url;
  a.rel = "noopener noreferrer";
  return element("li", "", a);
}

const step = (s) => element("li", "", element("details", "",
  element("summary", s.line), element("p", s.more), element("ul", "", ...s.sources.map(source))));

// `pour`: what the checker gives, null for a process without advice: the section goes away.
export function showPour(box, pour, language = "en") {
  box.hidden = !pour;
  box.replaceChildren();
  if (!pour) return;
  speak(box, language);
  const safety = element("ol", "", ...pour.steps.filter((s) => s.safety).map(step));
  const work = element("ol", "", ...pour.steps.filter((s) => !s.safety).map(step));
  work.start = safety.children.length + 1;
  const first = element("div", "", element("h3", pour.safety), safety);
  first.className = "safety";
  box.append(element("h2", pour.title), element("p", pour.intro), first, element("h3", pour.order), work);
}
