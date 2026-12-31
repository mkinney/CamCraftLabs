// The list of injection presses (CamCraftLabs#1672): a press chosen in it sets the dropdown, and the
// page's address names it (?press=<id>), so that the link can be sent to an owner of that press. The
// list itself is in the page from the build (presses.py). Original code.

// The press that an address names, or null.
export const sharedPress = (search) => new URLSearchParams(search).get("press")?.trim().toLowerCase() || null;

// `search` with the press `id` in it, or with none for "". What else it has stays as it is.
export function withPress(search, id) {
  const parts = search.replace(/^\?/, "").split("&").filter((p) => p && !/^press(=|$)/.test(p));
  if (id) parts.push(`press=${encodeURIComponent(id)}`);
  return parts.length ? `?${parts.join("&")}` : "";
}

// `table`: the list; `said`: its line for messages; `select`, `process`: the two dropdowns.
export function createPresses({ table, said, select, process }) {
  const links = [...table.querySelectorAll("a[data-press]")];
  let ready = false;

  const say = (text) => {
    said.textContent = text;
    said.hidden = !text;
    return text;
  };

  // The address names the press of the dropdown.
  const keepAddress = () => {
    const search = withPress(location.search, select.value);
    if (search !== location.search) history.replaceState(null, "", location.pathname + search + location.hash);
  };

  // The list and the address follow the dropdown.
  function show() {
    for (const a of links) {
      const chosen = a.dataset.press === select.value;
      a.closest("tbody").classList.toggle("chosen", chosen);
      a.textContent = chosen ? "Chosen" : "Use this press";
      a.nextElementSibling.hidden = !chosen;
    }
    keepAddress();
  }

  // Sets the dropdown. A press is for injection molding only (CamCraftLabs#972), so the process follows.
  function choose(id) {
    const entry = [...select.options].find((o) => o.value && o.value === id);
    if (!entry) return say(`This page does not know the press "${id}". The list has every press that it knows.`);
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
    // Before the checker is loaded, and for a new tab, the link opens its address.
    if (!link || !ready || e.ctrlKey || e.metaKey || e.shiftKey) return;
    e.preventDefault();
    choose(link.dataset.press);
  });
  select.addEventListener("change", () => {
    say("");
    show();
  });

  return {
    keepAddress,
    // Once the dropdown has its presses: takes the press of the page's address. Returns what to say.
    open() {
      ready = true;
      const id = sharedPress(location.search);
      return id ? choose(id) : "";
    },
  };
}
