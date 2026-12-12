// Static file server for the nc-lint web smoke test (CamCraftLabs#27): serves the build folder
// over Node's built-in http, no packages; original design. The .wasm type matters: with a wrong
// type the page falls back to reading the bytes (docs/nclint-web.md), and the smoke test should
// see the real path.
import { readFile } from "node:fs/promises";
import { createServer } from "node:http";
import { resolve, sep } from "node:path";

const MIME = {
  ".html": "text/html; charset=utf-8",
  ".js": "text/javascript; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".wasm": "application/wasm",
  ".nc": "text/plain; charset=utf-8",
};

export function startServer(dir) {
  const server = createServer((req, res) => {
    let pathname;
    try {
      pathname = decodeURIComponent(new URL(req.url, "http://smoke").pathname);
    } catch {
      // A malformed percent-escape (/%E0) would throw here and stop the process: answer 400.
      res.writeHead(400);
      res.end("bad path");
      return;
    }
    if (pathname === "/favicon.ico") {
      res.writeHead(204); // the page has no icon; keep the console clean
      res.end();
      return;
    }
    const file = resolve(dir, `.${pathname.endsWith("/") ? `${pathname}index.html` : pathname}`);
    if (file !== dir && !file.startsWith(dir + sep)) {
      res.writeHead(403);
      res.end("forbidden");
      return;
    }
    readFile(file).then(
      (body) => {
        res.writeHead(200, {
          "content-type": MIME[file.slice(file.lastIndexOf("."))] ?? "application/octet-stream",
          "content-length": body.length,
        });
        res.end(body);
      },
      () => {
        res.writeHead(404);
        res.end("not found");
      },
    );
  });
  return new Promise((done) => {
    server.listen(0, "127.0.0.1", () =>
      done({ server, url: `http://127.0.0.1:${server.address().port}/` }),
    );
  });
}
