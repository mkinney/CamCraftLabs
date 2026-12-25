// Tests of browser-session.mjs (CamCraftLabs#1308): which refusals of a WebDriver server are tried again. No browser.
// Run: node --test crates/machinability-web/web/browser-session.test.mjs

import assert from "node:assert/strict";
import test from "node:test";
import { openSession, webDriver } from "./browser-session.mjs";

const NOT_CREATED = { ok: false, value: { error: "session not created", message: "The session timed out while connecting to a Safari instance." } };
const CREATED = { ok: true, value: { sessionId: "s1" } };

// A server that is ready and gives `answers` to the requests for a session, the last one again and again.
function server(...answers) {
  const asked = [];
  const get = async (url, { method, body }) => {
    if (method === "GET") return { ok: true, json: async () => ({ value: { ready: true } }) };
    asked.push([url, JSON.parse(body)]);
    const { ok, value } = answers[Math.min(asked.length, answers.length) - 1];
    return { ok, json: async () => ({ value }) };
  };
  const lines = [];
  const open = () => openSession(webDriver("http://localhost:1", get), { browserName: "safari" }, { pause: 0, wait: 0, log: (l) => lines.push(l) });
  return { asked, lines, open };
}

test("a browser that starts at once is asked for one time", async () => {
  const s = server(CREATED);
  assert.deepEqual(await s.open(), { sessionId: "s1" });
  assert.deepEqual(s.asked, [["http://localhost:1/session", { capabilities: { alwaysMatch: { browserName: "safari" } } }]]);
  assert.deepEqual(s.lines, []);
});

test("a browser that did not start in time is asked for again, and the log says so", async () => {
  const s = server(NOT_CREATED, CREATED);
  assert.deepEqual(await s.open(), { sessionId: "s1" });
  assert.equal(s.asked.length, 2);
  assert.equal(s.lines.length, 1);
  assert.match(s.lines[0], /try 1 of 3.*timed out while connecting/);
});

test("a browser that never starts fails after three tries, with the words of the driver", async () => {
  const s = server(NOT_CREATED);
  await assert.rejects(s.open(), /session not created: The session timed out/);
  assert.equal(s.asked.length, 3);
});

test("any other refusal fails at once", async () => {
  const s = server({ ok: false, value: { error: "invalid argument", message: "no such capability" } }, CREATED);
  await assert.rejects(s.open(), /invalid argument: no such capability/);
  assert.equal(s.asked.length, 1);
});

test("a server that is not there is no browser that starts slowly", async () => {
  const call = webDriver("http://localhost:1", async () => {
    throw new TypeError("fetch failed");
  });
  await assert.rejects(openSession(call, {}, { wait: 0, pause: 0 }), /the WebDriver server did not start/);
});
