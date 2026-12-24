// The glossary page in headless Chrome (CamCraftLabs#1225): at 390 and 1200 px, light and dark, it does not scroll
// sideways, its text has enough contrast, the languages follow the address and the next visit, the keyboard works, and
// the marks become the text and the issue links of the page. It asks no other site for anything. CI runs it after the
// site build and uploads the pictures.
// Original code over headless Chrome's DevTools protocol; no npm packages: Node 22+.
//
// Usage: node scripts/site/glossary-test.mjs <site-dir> <picture-dir> [--chrome <path>]

import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { createServer } from "node:http";
import { extname, join, normalize, resolve, sep } from "node:path";
import { close, connect, findChrome, launch, sleep } from "../../crates/machinability-web/web/chrome.mjs";

const TYPES = { ".html": "text/html; charset=utf-8", ".css": "text/css", ".js": "text/javascript" };

function serve(dir) {
  const root = resolve(dir);
  const server = createServer(async (req, res) => {
    const path = decodeURIComponent(new URL(req.url, "http://x").pathname);
    let file = normalize(join(root, path));
    if (file !== root && !file.startsWith(root + sep)) return res.writeHead(403).end();
    if (path.endsWith("/")) file = join(file, "index.html");
    try {
      const body = await readFile(file);
      res.writeHead(200, { "content-type": TYPES[extname(file)] ?? "application/octet-stream" }).end(body);
    } catch {
      res.writeHead(404).end();
    }
  });
  return new Promise((ok) => server.listen(0, "127.0.0.1", () => ok(server)));
}

// Runs in the page: the width, and each kind of text whose contrast with what is behind it is under 4.5:1 (WCAG AA).
function look() {
  const rgb = (c) => (c.match(/[\d.]+/g) ?? []).map(Number);
  const light = (c) => {
    const [r, g, b] = c.slice(0, 3).map((v) => (v / 255 <= 0.04045 ? v / 255 / 12.92 : ((v / 255 + 0.055) / 1.055) ** 2.4));
    return 0.2126 * r + 0.7152 * g + 0.0722 * b;
  };
  const behind = (e) => {
    for (let p = e; p; p = p.parentElement) {
      const c = rgb(getComputedStyle(p).backgroundColor);
      if (c.length === 3 || c[3] > 0) return c;
    }
    return [255, 255, 255];
  };
  const kinds = [".g4", ".g3", ".g2", ".g1", ".gl-small", ".gl-word p", ".gl-mark", ".gl-langs [aria-pressed=true]",
    ".gl-langs [aria-pressed=false]", ".gl-act button", ".gl-marks p", ".gl-marks a", "thead th", "tbody th"];
  const faint = [];
  for (const k of kinds) {
    for (const e of [...document.querySelectorAll(`main ${k}`)].slice(0, 5)) {
      const [a, b] = [light(rgb(getComputedStyle(e).color)), light(behind(e))].sort((x, y) => y - x);
      if ((a + 0.05) / (b + 0.05) < 4.5) faint.push(`${k} ${((a + 0.05) / (b + 0.05)).toFixed(2)}`);
    }
  }
  const small = [...document.querySelectorAll("main button, main summary")].slice(0, 200)
    .map((e) => e.getBoundingClientRect()).filter((r) => r.width && (r.height < 24 || r.width < 24)).length;
  return { wide: document.documentElement.scrollWidth, faint, small, rows: document.querySelectorAll("#gl-rows tr").length };
}

async function main(argv) {
  const [dir, out] = argv.filter((a, i) => !a.startsWith("--") && argv[i - 1] !== "--chrome");
  assert.ok(dir && out, "usage: node scripts/site/glossary-test.mjs <site-dir> <picture-dir> [--chrome <path>]");
  const given = argv.includes("--chrome") ? argv[argv.indexOf("--chrome") + 1] : process.env.CHROME_PATH;
  await mkdir(out, { recursive: true });
  const server = await serve(dir);
  const base = `http://127.0.0.1:${server.address().port}/docs/glossary/`;
  const browser = await launch(findChrome(given));
  try {
    const { ws, api } = await connect(browser);
    const loads = [], away = [], errors = [];
    api.on((m) => {
      if (m.method === "Page.loadEventFired") loads.shift()?.();
      if (m.method === "Network.requestWillBeSent" && !m.params.request.url.startsWith(new URL(base).origin)) away.push(m.params.request.url);
      if (m.method === "Runtime.exceptionThrown") errors.push(m.params.exceptionDetails.exception?.description);
      if (m.method === "Page.javascriptDialogOpening") api.send("Page.handleJavaScriptDialog", { accept: true });
    });
    for (const domain of ["Page", "Network", "Runtime"]) await api.send(`${domain}.enable`);
    const run = async (expression) => {
      const { result, exceptionDetails } = await api.send("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true });
      assert.ok(!exceptionDetails, exceptionDetails?.exception?.description);
      return result.value;
    };
    const go = async (url) => {
      const loaded = new Promise((ok) => loads.push(ok));
      await api.send("Page.navigate", { url });
      await Promise.race([loaded, sleep(15_000)]);
    };
    const press = async (key, code, text) => {
      for (const type of ["keyDown", "keyUp"]) await api.send("Input.dispatchKeyEvent", { type, key, code: key, windowsVirtualKeyCode: code, text: type === "keyDown" ? text : undefined });
    };
    const heads = "[...document.querySelectorAll('#gl-head th')].slice(1).map((e) => e.firstChild.textContent).join()";

    // The choice: from the address, in the address, and on the next visit.
    await go(`${base}?lang=nl,sv,nothing`);
    assert.equal(await run(heads), "Dutch,Swedish");
    await run("[...document.querySelectorAll('#gl-langs button')].find((b) => b.textContent.startsWith('Romanian')).click()");
    assert.equal(await run("location.search"), "?lang=nl,sv,ro");
    await go(base);
    assert.equal(await run(heads), "Dutch,Swedish,Romanian", "the choice is not kept");
    // The search: another language, without its accents.
    await run("{const s = document.getElementById('gl-search'); s.value = 'spannfutter'; s.dispatchEvent(new Event('input'))}");
    assert.match(await run("document.getElementById('gl-rows').textContent"), /Found: .*Spannfutter.* \(German\)/i);
    await run("{const s = document.getElementById('gl-search'); s.value = ''; s.dispatchEvent(new Event('input'))}");

    // The open terms (CamCraftLabs#1243): every term has a row, and one without a word takes a suggestion.
    const open = "LABS_GLOSSARY.terms.filter((t) => !Object.values(t[2]).flat().some((w) => w[0]))";
    const [terms, none] = await run(`[LABS_GLOSSARY.terms.length, ${open}.length]`);
    assert.equal(await run("document.querySelectorAll('#gl-rows tr').length"), terms, "a term has no row");
    assert.equal(await run("document.getElementById('gl-count').textContent"), `${terms} of ${terms} terms, ${none} open`);
    if (none) {
      await run("document.getElementById('gl-open').click()");
      assert.equal(await run("document.querySelectorAll('#gl-rows tr').length"), none, "not only the open terms");
      const asked = await run(`(async () => {
        const box = document.querySelector('#gl-rows details');
        box.open = true;
        await new Promise((ok) => setTimeout(ok, 100));
        return box.querySelector('button').textContent;
      })()`);
      assert.match(asked, /suggest a word/);
      await run("document.getElementById('gl-open').click()");
    }

    // With the keyboard: open a word, say that it is right.
    await run("document.querySelector('#gl-rows summary').focus()");
    await press("Enter", 13, "\r");
    await sleep(100);
    assert.ok(await run("document.querySelector('#gl-rows details').open"), "Enter does not open a word");
    await press("Tab", 9);
    assert.match(await run("document.activeElement.textContent"), /right/, "Tab does not reach the button of the word");
    await press("Enter", 13, "\r");
    assert.equal(await run("document.getElementById('gl-number').textContent"), "1 word marked");
    // A better word for the second term, with what must not become a new cell of the line.
    await run(`(async () => {
      const box = document.querySelectorAll('#gl-rows tr')[1].querySelector('details');
      box.open = true;
      await new Promise((ok) => setTimeout(ok, 100));
      box.querySelector('button[aria-expanded]').click();
      const [b, n] = box.querySelectorAll('input');
      b.value = 'a | <b>"x"</b>';
      n.value = 'why';
      [...box.querySelectorAll('button')].find((e) => e.textContent === 'Keep').click();
    })()`);
    assert.equal(await run("document.querySelectorAll('#gl-rows b b, #gl-rows .gl-mark b').length"), 0, "markup became HTML");
    const href = await run("document.querySelector('#gl-issues a').href");
    const body = new URL(href).searchParams.get("paragraph").split("\n");
    assert.match(body.find((l) => l.endsWith("| right")) ?? "", /^nl \| [^|]+ \| [^|]+ \| right$/);
    assert.match(body.find((l) => l.includes("better:")) ?? "", /^nl \| [^|]+ \| [^|]+ \| better: a \/ <b>"x"<\/b> \| why$/);

    for (const scheme of ["light", "dark"]) {
      await api.send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: scheme }] });
      for (const width of [390, 1200]) {
        await api.send("Emulation.setDeviceMetricsOverride", { width, height: 900, deviceScaleFactor: 1, mobile: width < 600 });
        await go(`${base}?lang=sv,nl,ro,zh-CN`);
        await run("(async () => {document.querySelectorAll('#gl-rows tr')[2].querySelector('details').open = true; await new Promise((ok) => setTimeout(ok, 200))})()");
        const seen = await run(`(${look})()`);
        const height = await run("Math.min(document.documentElement.scrollHeight, 2600)");
        const clip = { x: 0, y: 0, width, height, scale: 1 };
        const shot = await api.send("Page.captureScreenshot", { format: "png", captureBeyondViewport: true, clip });
        await writeFile(join(out, `glossary-${width}-${scheme}.png`), Buffer.from(shot.data, "base64"));
        assert.ok(seen.rows > 500, `${width} ${scheme}: ${seen.rows} rows`);
        assert.ok(seen.wide <= width, `${width} ${scheme}: the page scrolls sideways: ${seen.wide} px wide`);
        assert.deepEqual(seen.faint, [], `${width} ${scheme}: text with too little contrast`);
        assert.equal(seen.small, 0, `${width} ${scheme}: buttons or words under 24 px`);
        console.log(`glossary: ${width} px ${scheme} ok (${seen.rows} rows)`);
      }
    }
    // The marks are kept, a long list becomes several issues, and Clear asks and clears.
    assert.equal(await run("document.getElementById('gl-number').textContent"), "2 words marked", "the marks are not kept");
    await run(`{const m = {}; for (const t of LABS_GLOSSARY.terms.slice(0, 150)) m["ja|" + t[0]] = {w: "", b: "語".repeat(20), n: ""};
      localStorage.setItem("labs-glossary-marks", JSON.stringify(m))}`);
    await go(base);
    const links = await run("[...document.querySelectorAll('#gl-issues a')].map((a) => a.href)");
    assert.ok(links.length > 1 && links.every((l) => l.length <= 7000), "a long list is not cut into parts");
    const sent = links.flatMap((l) => new URL(l).searchParams.get("paragraph").split("\n").filter((x) => x.startsWith("ja |")));
    assert.equal(sent.length, 150, "a mark is lost between the parts");
    await run("document.getElementById('gl-clear').click()");
    assert.equal(await run("document.getElementById('gl-marks').hidden + localStorage.getItem('labs-glossary-marks')"), "true{}");
    assert.deepEqual(away, [], "a request to another site");
    assert.deepEqual(errors, [], "an error in a script");
    ws.close();
  } finally {
    await close(browser);
    server.close();
  }
}

main(process.argv.slice(2)).catch((e) => {
  console.error(`glossary: ${e.message}`);
  process.exit(1);
});
