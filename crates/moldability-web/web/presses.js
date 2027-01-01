// The list of injection presses (CamCraftLabs#1672): a press chosen in it sets the dropdown, and the
// page's address names it (?press=<id>), so that the link can be sent to an owner of that press. The
// list itself is in the page from the build (presses.py). A file, a link and a click in the list can all
// come before the checker is loaded, when the dropdown has no press yet: so the press that is asked for
// is kept here, and never read back from the address or the dropdown. Original code.

// The press that an address names, or null.
export const sharedPress = (search) => new URLSearchParams(search).get("press")?.trim().toLowerCase() || null;

// `search` with the press `id` in it, or with none for "". What else it has stays as it is.
export function withPress(search, id) {
  const parts = search.replace(/^\?/, "").split("&").filter((p) => p && !/^press(=|$)/.test(p));
  if (id) parts.push(`press=${encodeURIComponent(id)}`);
  return parts.length ? `?${parts.join("&")}` : "";
}

// `table`: the list; `said`: its line for messages; `select`, `process`: the two dropdowns.
// `asked` is the press of the page's address or the one chosen since; it stays also when the page does
// not know it (`unknown`), until another choice, so that each check can say so.
export function createPresses({ table, said, select, process }) {
  const links = [...table.querySelectorAll("a[data-press]")];
  let ready = false; // the dropdown has its presses
  let asked = sharedPress(location.search) ?? "";
  let unknown = false;

  const say = (text) => {
    said.textContent = text;
    said.hidden = !text;
    return text;
  };

  const nameOf = (link) => link.closest("tbody").querySelector(".press-name").textContent;

  // The address names the press that is asked for.
  const keepAddress = () => {
    const search = withPress(location.search, asked);
    if (search !== location.search) history.replaceState(null, "", location.pathname + search + location.hash);
  };

  // The list and the address follow the choice.
  function show() {
    for (const a of links) {
      const chosen = !unknown && a.dataset.press === asked;
      a.closest("tbody").classList.toggle("chosen", chosen);
      a.textContent = chosen ? "Chosen" : "Use this press";
      // All these links have the same words: a screen reader's list of links needs the name too.
      a.setAttribute("aria-label", `${a.textContent}: ${nameOf(a)}`);
      a.nextElementSibling.hidden = !chosen;
    }
    keepAddress();
  }

  // Takes the press `id`, and sets the dropdown once that has its presses (open() does it for a choice
  // before). A press is for injection molding only (CamCraftLabs#972), so the process follows.
  function choose(id) {
    asked = id;
    unknown = false;
    if (!ready) {
      show();
      return say(`Press for the next check: ${nameOf(links.find((a) => a.dataset.press === id))}.`);
    }
    const entry = [...select.options].find((o) => o.value && o.value === id);
    if (!entry) {
      unknown = true;
      select.value = "";
      show();
      return say(`This page does not know the press "${id}". The list has every press that it knows.`);
    }
    if (process.value !== "injection") {
      process.value = "injection";
      process.dispatchEvent(new Event("change"));
    }
    select.value = id;
    show();
    return say(`Press for the next check: ${entry.textContent}.`);
  }

  table.addEventListener("click", (e) => {
    const link = e.target.closest("a[data-press]");
    // For a new tab, the link opens its address.
    if (!link || e.ctrlKey || e.metaKey || e.shiftKey) return;
    e.preventDefault();
    choose(link.dataset.press);
  });
  select.addEventListener("change", () => {
    asked = select.value;
    unknown = false;
    say("");
    show();
  });
  // Back and forward between the places of this page (#presses, #machine): an address from before the
  // last choice gets the press of the page, as the page keeps its choice.
  addEventListener("popstate", keepAddress);

  return {
    // The page's address `address` (a path and its query) with the press in it.
    address(address) {
      const [path, search = ""] = address.split("?");
      return path + withPress(search, asked);
    },
    // Once the dropdown has its presses: sets it to the press that is asked for. Returns what to say.
    open() {
      ready = true;
      return asked ? choose(asked) : "";
    },
    // What a check must say when it runs without the press that the address names, or "".
    unused() {
      if (unknown) return `Checked without a press: this page does not know the press "${asked}".`;
      if (!asked || process.value === "injection") return "";
      return `Checked without the press ${select.selectedOptions[0].textContent}: a press is for injection molding only.`;
    },
  };
}
