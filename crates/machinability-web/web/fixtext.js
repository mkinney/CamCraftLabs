// The text of an "Apply fix" outcome on the page (CamCraftLabs#334), without the page: the line
// when the fix is done, and the reason, the next step and the radius to try again with when it is
// refused. Original code; no DOM here, so Node tests it directly (fixtext.test.mjs).

import { t, tn } from "./i18n.js";

// The one rule with a fix on the page (CamCraftLabs#264).
export const FIX_RULE = "MACH-SHARP-CORNER";

// True when the report has a finding the page can fix: the "Round all sharp inside corners"
// button and the card buttons are shown only then.
export const hasFixFinding = (findings) => (findings ?? []).some((f) => f.rule_id === FIX_RULE);

// The line of a fix that is done: `name` the changed file, `o` the answer's outcome, `left` the
// number of findings of the changed part.
export function doneText(name, o, left) {
  const corners = tn(o.corners, "{n} corner", "{n} corners");
  const findings = tn(o.gone.length, "{n} finding", "{n} findings");
  return t("{name}: {corners} rounded with R{radius}; {findings} gone, {left} left.", { name, corners, radius: Number(o.radius.toFixed(2)), findings, left });
}

// A refused fix: {text, next, retry}. `text` names the file and the reason (with the radius tried
// and the largest that fits, when the radius was too large: src/fixweb.rs); `next` is what to do
// now; `retry` the radius to try again with, or null.
export function refusal(name, r) {
  const fits = r.radius_fits;
  const retry = typeof fits === "number" && Number.isFinite(fits) && fits > 0 ? fits : null;
  const text = t("Cannot apply the fix to {name}: {error}. Nothing was changed.", { name, error: r.error });
  const next =
    retry !== null
      ? t("Try again with R{radius} (it goes in the Corner radius field), or round these corners in your CAD program.", { radius: retry })
      : t("Round these corners in your CAD program, or with the SolidCraft plugin.");
  return { text, next, retry };
}
