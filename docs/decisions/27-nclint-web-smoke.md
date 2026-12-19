---
issue: 27
summary: "nc-lint web headless smoke test: drives the system Chrome over the DevTools protocol with Node's built-in WebSocket (no new dependency), and checks in CI that the picker equals the engine's list, the seeded findings cite document and page, every control lints, and the console stays clean"
---

## CamCraftLabs#27 - nc-lint web: the headless-browser smoke test, with no new dependency

This completes item 3 of CamCraftLabs#96, the last open item of CamCraftLabs#27's "Done means" after its audit.

**Decided.** A smoke test, `crates/nclint-web/web/smoke.mjs`, that serves the built page, opens it in the system's Google Chrome or Chromium in headless mode, and drives it over the DevTools protocol with Node's built-in WebSocket: no npm packages, Node 22 or later. In a real browser it checks the three things the manual browser check of CamCraftLabs#96 item 1 recorded: the control picker lists every built-in rule set and equals the engine's own list (through the same `glue.js` and `.wasm` the page uses); the seeded program shows the findings on lines 5 and 6 with document, page, fact and rule link; and every control in the picker lints the program. It also fails on any console error, uncaught exception or CSP violation, so the no-upload policy is enforced in a real browser, not only by a text scan. It runs as a step of the existing `nclint-web` CI job, on the runner's preinstalled Chrome. The job carries a 15-minute timeout so a future hang is cheap, and the test closes the DevTools socket, waits for Chrome to exit and only then removes the browser profile, so a failed run can neither race the browser's writes nor hang the job. Every control's check also requires the status to name the control just selected, so a control that stops re-linting fails the test.

**Why.** The audit gated this item on "the new dev dependency and the CI minutes". This design adds no dependency at all: the DevTools protocol needs only a WebSocket client, and Node 22 has one built in (checked: `WebSocket` is a function on v22.23.5), so the repo's "no npm package" promise for the page holds and fold-in gets nothing new to justify. The runner images list Google Chrome as preinstalled on `ubuntu-latest` (actions/runner-images), so the added CI cost is one step of a few seconds on the existing job, not a browser download. And the check moves from a one-off manual note to a regression test: the page's "runs in a real browser" done-means stays true as rule sets and page code change, and a new built-in rule set is covered in the browser the day it lands, like the Rust test of CamCraftLabs#96 item 2.

**Dropped.**

- Playwright or Puppeteer: a `package.json` and `node_modules` in a repo with neither, and for Playwright a browser download — the dependency and the CI minutes this item was gated on. AGENTS.md justifies every new dependency.
- Selenium with the runner's ChromeDriver: another binary to find, and the WebDriver wire on top of the DevTools protocol the browser already speaks; `Runtime.evaluate` and the console events are all this needs.
- `--dump-dom` or `--print-to-pdf`: they cannot press the button or read the console.
- Test hooks in the page (a query parameter that auto-runs): the page and its privacy scan stay as they are; the test drives the real UI — the picker, the button, the findings list.
- A Rust test: the `.wasm` and `glue.js` path is already covered natively by `tests/report.rs` and `web/test.mjs`; what was untested was the DOM code in a real browser.
- Keeping the manual check as the verification: it was done once, on one build, on one machine, and a page change would regress it silently.

**Cost to change.** Low. Swapping the browser engine (Firefox, for example) touches only the launch and protocol parts of `smoke.mjs`; the three checks are page-level and stay. Dropping the engine-derived picker list back to named controls would reintroduce the drift CamCraftLabs#96 item 2 removed. If the DevTools endpoint ever demands an origin allow-list, one launch flag (`--remote-allow-origins`) covers it; Node's WebSocket sends no `Origin` header today (checked), so it is not needed now.
