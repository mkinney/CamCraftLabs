// The text of an "Apply fix" outcome on the page (CamCraftLabs#334), without the page: the line
// when the fix is done, and the reason, the next step and the radius to try again with when it is
// refused. Original code; no DOM here, so Node tests it directly (fixtext.test.mjs).

// The one rule with a fix on the page (CamCraftLabs#264).
export const FIX_RULE = "MACH-SHARP-CORNER";

// True when the report has a finding the page can fix: the "Round all sharp inside corners"
// button and the card buttons are shown only then.
export const hasFixFinding = (findings) => (findings ?? []).some((f) => f.rule_id === FIX_RULE);

const plural = (n, word) => `${n} ${word}${n === 1 ? "" : "s"}`;

// The line of a fix that is done: `name` the changed file, `o` the answer's outcome, `left` the
// number of findings of the changed part.
export function doneText(name, o, left) {
  return `${name}: ${plural(o.corners, "corner")} rounded with R${Number(o.radius.toFixed(2))}; ${plural(o.gone.length, "finding")} gone, ${left} left.`;
}

// A refused fix: {text, next, retry}. `text` names the file and the reason (with the radius tried
// and the largest that fits, when the radius was too large: src/fixweb.rs); `next` is what to do
// now; `retry` the radius to try again with, or null.
export function refusal(name, r) {
  const fits = r.radius_fits;
  const retry = typeof fits === "number" && Number.isFinite(fits) && fits > 0 ? fits : null;
  const text = `Cannot apply the fix to ${name}: ${r.error}. Nothing was changed.`;
  const next =
    retry !== null
      ? `Try again with R${retry} (it goes in the Corner radius field), or round these corners in your CAD program.`
      : "Round these corners in your CAD program, or with the SolidCraft plugin.";
  return { text, next, retry };
}
