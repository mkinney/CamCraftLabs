// What a fix leaves on the page (CamCraftLabs#264, #334), and how it stays there when the list of findings is
// written anew, as a change of the language does (CamCraftLabs#1676): the fixed part with its download link,
// and a refused fix with its button to try again. Original code; text is put in the page with textContent only.

import { doneCard, outcomeOf, reveal, showFixed, showRefusal, titleAfter } from "./fixcard.js";
import { refusal } from "./fixtext.js";

// get(id): the page's element; say(message): the status line; showResult(r, options, same): shows a result,
// `same`: the one on the page in other words.
export function createFixKept(get, say, showResult) {
  let fix = null; // the fix whose part is on the page: {source, made, request, name, href, card, line, at, done}
  let refused = null; // the last fix, when it was refused: {pick, name, r}

  // The refusal, where its button is now. One click tries again with the radius that fits; it stays in the
  // field for the next fix.
  function showRefused(focus = false) {
    const { button, box } = outcomeOf(get("findings"), refused.pick) ?? { button: get("fix-all"), box: get("fix-all-outcome") };
    if (!button) return;
    const retry = (radius) => {
      get("fix-radius").value = String(radius);
      button.click();
    };
    showRefusal(box, refusal(refused.name, refused.r), retry, focus);
  }

  // r: the module's answer to the fix; `same`: the one on the page in another language.
  function show(r, same = false) {
    const { request, name, href, card, line } = fix;
    const made = showFixed({ link: get("fix-download"), summary: get("fix-summary"), list: get("fix-lines") }, r, href, name);
    say(made.line);
    // The card's findings are gone, so the card is too: a "Fixed" card takes its place (written).
    if (card) fix.done = doneCard(titleAfter(card, r.outcome.gone[line]), made.line, made.summary, made.lines, href, name);
    showResult(r, request.options, same);
    // A fix without a card has its link only here, so it shows also when no sharp corner is left and the
    // section "Apply fix" goes away (CamCraftLabs#1692). A "Fixed" card has a link of its own.
    get("fix-result").hidden = !!fix.done && get("fix").hidden;
  }

  return {
    forget() {
      fix = refused = null;
    },
    // The fix that made `file`, for the same fix in another language, or null.
    of: (file) => (file && fix?.made === file ? fix : null),
    show,
    refuse(pick, name, r) {
      refused = { pick, name, r };
      say(() => refusal(name, r).text);
      showRefused(true);
    },
    // A fix that is done. `from`: {card, at} for the button of a card, null for all corners.
    done(from, r, { source, made, request, name, href }) {
      refused = null;
      // The title of the card in another language comes from the line of its first finding.
      const line = r.outcome.gone.findIndex((l) => l.what === from?.card.first.what);
      fix = { source, made, request, name, href, card: from?.card, line, at: from?.at, done: null };
      show(r);
      reveal(fix.done?.box ?? get("fix-result"));
    },
    // The list of findings was written anew: what a fix left in it goes in again.
    written() {
      const list = get("findings");
      if (fix?.done) list.insertBefore(fix.done.li, list.children[fix.at] ?? null);
      if (refused) showRefused();
    },
  };
}
