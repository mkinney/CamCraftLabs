// The name of the file the page checks, shown under the file chooser (CamCraftLabs#333). The same
// line for a dropped file, a chosen one, the example part and a fixed part ("part-fixed.step"):
// the chooser itself is emptied after each pick and says nothing about a drop. Original code.

import { live, t } from "./i18n.js";

// The text of the line for a file name.
export const checkingText = (name) => t("Checking: {name}", { name });

// Shows `name` in `line` (an element), or hides the line when there is no file (null or undefined).
export function showFileName(line, name) {
  live(line, () => {
    line.textContent = name ? checkingText(name) : "";
  });
  line.hidden = !name;
}
