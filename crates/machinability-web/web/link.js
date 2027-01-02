// A part from a link (CamCraftLabs#429): gets a public file by its address, so that the page checks it
// like a dropped file. Original code; the Workshop part follows the Workshop's public documentation
// (github.com/tangency-labs/workshop-docs, AGENTS.md "Public API") and SolidCraft's published reader of
// the same index (MIT OR Apache-2.0: crates/ui-egui/src/workshop/index.rs), in our own words.
// It knows nothing of the page it runs on: `check` is the page's own rule for which files it takes
// (files.js notChecked), so another page (moldability, CamCraftLabs#428) can use it as it is.

import { MAX_FILE_MB } from "./files.js";
import { Told, t, told } from "./i18n.js";

// Public files only: no cookies, no sign-in, and the other site is not told which page asks.
const PUBLIC = { credentials: "omit", referrerPolicy: "no-referrer" };
const web = (url) => fetch(url, PUBLIC);

export const WORKSHOP = "workshop.solidcraft.io";
const WORKSHOP_INDEX = "https://workshop.solidcraft.io/api/index.json";
// Off until the Workshop's maintainers agree that this page reads their index: the issue asks for
// that before the page relies on it. Off, a Workshop page gets "download it there, then drop it here".
export const WORKSHOP_AGREED = false;

const MAX_BYTES = MAX_FILE_MB * 1024 * 1024;
const HOW = "Link to"; // the verb in the page's message, as "Drop" and "Choose" are

// A problem with a plain message for the person, as opposed to a fault in this code.
class LinkError extends Told {}

// The address that a pasted text means, as a URL. A file's page on GitHub becomes the file itself.
export function parseLink(text) {
  let url;
  try {
    url = new URL(text.trim());
  } catch {
    throw new LinkError("That is not a link. Paste the whole address, starting with https.");
  }
  if (url.protocol !== "https:") throw new LinkError("Only https links are read. Download the file, then drop it here.");
  if (url.username || url.password) throw new LinkError("That link has a sign-in in it. Only public files are read.");
  const page = url.hostname === "github.com" && url.pathname.match(/^\/([^/]+\/[^/]+)\/(?:blob|raw)\/(.+)$/);
  return page ? new URL(`https://raw.githubusercontent.com/${page[1]}/${page[2]}`) : url;
}

// The file name at the end of an address ("" when it has none).
export function linkName(url) {
  const last = url.pathname.split("/").pop();
  try {
    return decodeURIComponent(last);
  } catch {
    return last;
  }
}

// {owner, slug} of a Workshop model page, or null for an address that is not a Workshop item page.
export function workshopModel(url) {
  const m = url.hostname === WORKSHOP && url.pathname.match(/^\/(model|plugin|part|library)\/([^/]+)\/([^/]+)\/?$/);
  if (!m) return null;
  if (m[1] !== "model") throw new LinkError("That Workshop page is a {kind}, not a model. Link to a model's page.", { kind: m[1] });
  return { owner: m[2].toLowerCase(), slug: m[3].toLowerCase() };
}

const numbers = (v) => v.split(".").map(Number);
const newer = (a, b) => {
  const [x, y] = [numbers(a.version), numbers(b.version)];
  return y[0] - x[0] || y[1] - x[1] || y[2] - x[2];
};

// The file to check of a model in the Workshop's index: {name, url, size, sha256}. The newest version
// that is not withdrawn; its STEP file when the index lists one, else its SolidCraft design.
export function pickFile(index, { owner, slug }) {
  const model = `${owner}/${slug}`;
  const item = index.items?.find((i) => i.kind === "model" && i.owner?.toLowerCase() === owner && i.slug?.toLowerCase() === slug);
  if (!item || index.delisted?.some((d) => d.id === item.id)) throw new LinkError("The Workshop lists no model {model}.", { model });
  const blocks = (index.revoked ?? []).filter((r) => r.severity === "block");
  const withdrawn = (v) => blocks.some((r) => r.id === item.id && (!r.version || r.version.replace(/^v/, "") === v.version));
  const version = (item.versions ?? []).filter((v) => /^\d+\.\d+\.\d+$/.test(v.version) && !withdrawn(v)).sort(newer)[0];
  const files = version?.files ?? [];
  const file = files.find((f) => /\.(step|stp)$/i.test(f.name)) ?? files.find((f) => f.role === "design");
  if (!file) throw new LinkError("The Workshop has no file to check for {model}.", { model });
  if (blocks.some((r) => [].concat(r.sha256 ?? []).includes(file.sha256))) throw new LinkError("The Workshop has withdrawn the file of {model}.", { model });
  // As SolidCraft does: a model's file comes from the Workshop itself, never from elsewhere.
  const from = new URL(file.url);
  if (from.protocol !== "https:" || from.hostname !== WORKSHOP) throw new LinkError("The file of {model} is not on the Workshop.", { model });
  return { name: file.name, url: from, size: file.size, sha256: file.sha256 };
}

// Asks for an address. A browser does not say why a request failed: a site that does not let other
// pages read its files (CORS) looks the same as one that is down, so the message names both.
async function ask(url, get) {
  let r;
  try {
    r = await get(url.href);
  } catch {
    throw new LinkError("{site} does not let this page read the file, or it did not answer. Download it, then drop it here.", { site: url.hostname });
  }
  if (!r.ok) throw new LinkError("{site} did not give the file (HTTP {status}). Check the link; only public files are read.", { site: url.hostname, status: r.status });
  if (/^text\/html/i.test(r.headers.get("content-type") ?? "")) {
    throw new LinkError("{site} sent a web page, not a file. Open the link, download the file, then drop it here.", { site: url.hostname });
  }
  return r;
}

// The body of an answer, or null when it is over the limit. The stated length is looked at first; as a
// site may state none, reading also stops as soon as the limit is passed (CamCraftLabs#379).
async function read(r) {
  if (Number(r.headers.get("content-length")) > MAX_BYTES) {
    await r.body?.cancel();
    return null;
  }
  const chunks = [];
  let size = 0;
  const reader = r.body.getReader();
  for (let part = await reader.read(); !part.done; part = await reader.read()) {
    size += part.value.length;
    if (size > MAX_BYTES) {
      await reader.cancel();
      return null;
    }
    chunks.push(part.value);
  }
  return new Blob(chunks);
}

async function download(url, get) {
  const r = await ask(url, get);
  try {
    return await read(r);
  } catch {
    throw new LinkError("The download from {site} stopped. Try again, or download the file and drop it here.", { site: url.hostname });
  }
}

async function workshopFile(model, get) {
  const body = await download(new URL(WORKSHOP_INDEX), get);
  let index;
  try {
    index = JSON.parse(await body.text());
  } catch {
    throw new LinkError("The Workshop's list of models does not read. Download it, then drop it here.");
  }
  return pickFile(index, model);
}

async function sha256(blob) {
  const digest = await crypto.subtle.digest("SHA-256", await blob.arrayBuffer());
  return [...new Uint8Array(digest)].map((b) => b.toString(16).padStart(2, "0")).join("");
}

// An answer with its error in the language of the moment that reads it.
const refuse = (write) => ({
  get error() {
    return write();
  },
});

// The file of a link: {file} (a File, as from a drop) or {error} (a plain message). A name the page
// does not take and a size over the limit are refused before anything is downloaded.
export async function fetchPart(text, check, { get = web, workshop = WORKSHOP_AGREED } = {}) {
  try {
    const url = parseLink(text);
    const model = workshopModel(url);
    if (model && !workshop) {
      throw new LinkError("This page does not read SolidCraft Workshop pages yet. Download the model there, then drop it here.");
    }
    const part = model ? await workshopFile(model, get) : { name: linkName(url), url, size: 0 };
    const refused = check(part.name ? part : null, HOW);
    if (refused) return refuse(() => refused.text);
    const blob = await download(part.url, get);
    if (!blob) return refuse(() => check({ name: part.name, size: MAX_BYTES + 1 }, HOW).text);
    if (part.sha256 && (await sha256(blob)) !== part.sha256) {
      throw new LinkError("The download of {name} is not the file that the Workshop lists. It was not checked.", { name: part.name });
    }
    return { file: new File([blob], part.name) };
  } catch (e) {
    if (e instanceof LinkError) return refuse(told(e));
    throw e;
  }
}

// The link in the page's own address (?url=<link>), or null.
export const sharedLink = (search) => new URLSearchParams(search).get("url")?.trim() || null;

// The page's address that opens `link` straight away; without a link, the plain page.
export const pageAddress = (path, link) => (link ? `${path}?url=${encodeURIComponent(link)}` : path);

// The link box: `open(text)` runs on the button and on Enter. Returns ready(), which turns the button
// on once the page can check a part.
export function createLinkBox({ input, button }, open) {
  const go = () => {
    if (!button.disabled && input.value.trim()) open(input.value.trim());
  };
  button.addEventListener("click", go);
  input.addEventListener("keydown", (e) => {
    if (e.key === "Enter") go();
  });
  return {
    ready: () => {
      button.disabled = false;
    },
  };
}

// The page's link wiring (CamCraftLabs#429): the address that names the linked part, the box, and a
// part from a link checked as if it were dropped. `pick()` claims this link as the newest one and
// `fresh(mine)` says whether a newer file or link has come since; `useFile(file, how, link)` checks
// a file; `clear(write)` stops showing the last result; `say(write)` writes the page's status line (`write()`
// gives its text);
// `check` is the page's rule for which files it takes (files.js notChecked). `address(path, link)`: the
// page's address for a link or null, for a page that keeps more in it (the press of the moldability page).
export function createLinkFlow({ input, button }, { pick, fresh, useFile, clear, say, check, address = pageAddress }) {
  // The page's address names the linked part being checked (?url=<link>), so that it can be shared;
  // any other file takes the link out of it again.
  const showAddress = (link) => history.replaceState(null, "", address(location.pathname, link));
  async function useLink(link) {
    const mine = pick();
    clear(() => t("Getting the file from {link}...", { link }));
    let r;
    try {
      r = await fetchPart(link, check);
    } catch (e) {
      // fetchPart answers its own faults with a plain message; anything else is a surprise, and the
      // page must not stay on "Getting the file..." with no answer.
      if (!fresh(mine)) return;
      showAddress(null);
      say(() => t("The link did not work: {error}. Download it, then drop it here.", { error: e.message }));
      return;
    }
    if (!fresh(mine)) return;
    if (r.error) {
      // The address must not open a part the page is not showing.
      showAddress(null);
      say(() => r.error);
    } else {
      await useFile(r.file, "Link to", link);
    }
  }
  const box = createLinkBox({ input, button }, useLink);
  return {
    showAddress,
    ready: box.ready,
    // The link in the page's own address (?url=), if it has one: the box takes it, the part is checked.
    async openShared() {
      const link = sharedLink(location.search);
      if (!link) return;
      input.value = link;
      await useLink(link);
    },
  };
}
