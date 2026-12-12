// Tests of the browser start in chrome.mjs, with a shell script in place of Chrome (no browser):
// a start that hangs is stopped and tried once more. Original code; Node 22+, no npm packages.

import assert from "node:assert/strict";
import { mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";

import { close, launch } from "./chrome.mjs";

// A stand-in that opens its "DevTools port" only from start number `good` on. It logs the profile
// folder of each start, one per line.
async function fakeChrome(t, good) {
  const dir = await mkdtemp(join(tmpdir(), "fake-chrome-"));
  t.after(() => rm(dir, { recursive: true, force: true }));
  const path = join(dir, "chrome");
  const log = join(dir, "starts");
  const script = `#!/bin/sh
for a in "$@"; do case "$a" in --user-data-dir=*) profile="\${a#--user-data-dir=}" ;; esac; done
echo "$profile" >> "${log}"
if [ "$(wc -l < "${log}")" -ge ${good} ]; then echo 4567 > "$profile/DevToolsActivePort"; fi
exec sleep 60
`;
  await writeFile(path, script, { mode: 0o755 });
  return { path, starts: async () => (await readFile(log, "utf8")).trim().split("\n") };
}

test("a browser that hangs at its first start is started again with a fresh profile", async (t) => {
  const fake = await fakeChrome(t, 2);
  const browser = await launch(fake.path, null, 3_000);
  try {
    assert.equal(browser.port, 4567);
    const starts = await fake.starts();
    assert.equal(starts.length, 2);
    assert.notEqual(starts[0], starts[1]);
    assert.equal(browser.profile, starts[1]);
  } finally {
    await close(browser);
  }
});

test("a browser that never opens its port is an error after two starts", async (t) => {
  const fake = await fakeChrome(t, 99);
  await assert.rejects(launch(fake.path, null, 1_500), /did not open its DevTools port/);
  assert.equal((await fake.starts()).length, 2);
});
