# External tools on the evaluation site

The site registry accepts `url = "https://example.org/tool/"` on a web tool
in scripts/site/tools.toml or an independent scripts/site/tools.d/*.toml file.
The destination must be HTTPS, with a host and no credentials or whitespace.
The index and shared top bar use this address instead of a local page.

New tools use an independent fragment. Include `id`, `row`, `group`, `web`,
`url`, `description` and `issues`. `label` controls
the top bar text. The description is used when no README utility row exists.
The checker permits only the registered destination as an anchor, never an
external script or arbitrary links on the same host.

## A tool whose page is served here

`repo = "owner/name"` in place of `url`, as in tools.d/nc2sc.toml, puts the page
itself at `<site>/<id>/` (CamCraftLabs#1425,
[decision](../decisions/1425-tool-pages.md)). The tool's repository builds and
tests the page and puts it on its release `page`; scripts/site/tool_pages.py
takes the newest good one in at each build of the site. How a new page gets
live: [site-deploy.md](../site-deploy.md), "Pages of other repositories".

The page gets the shared top bar and `labs-tool.css`
(scripts/site/tool_pages.css), which gives the bar its colours there. Where
the links fold up, the menu opens over the page and does not move it.
While a drawing is open (`main.working`), the page's `#view` ends in the window:
topbar.js measures where it begins, so a new page may have more or less above
it. Where less than 40 % of the window is left, the page scrolls instead.
scripts/site/drawing-room.mjs, a part of tool-pages-test.mjs, checks this.
The build also replaces the page's own tab icon with the Labs fox and adds
`'self'` to `img-src` in the page's Content-Security-Policy, so the bar's
pictures can load (scripts/site/topbar.py, CamCraftLabs#1494).

On Cloudflare Pages the page's files stand in a folder for each version, and the
page finds them through `<base>` (scripts/site/tool_versions.py,
[decision](../decisions/1530-tool-page-versions.md)). Its policy gets
`base-uri 'self'` for that. So a page must not have a `<base>` of its own, and a
new tool needs its `no-cache` rule in scripts/site/pages_headers. The scripts and
styles of the page are not changed.

To look at one on your own machine, with a page file that you downloaded:
`python3 -I scripts/site/tool_pages.py take OUT --local nc2sc=nc2sc-page-<commit>.tar.gz`.

## The top bar

The top bar puts external tools and translations before support. The docs
index marks translations as the current page; nested docs mark the section.
The links stand in the bar on one or two lines. Only where they need more (a
phone) does scripts/site/topbar.js fold them into the All tools button, with the
name of the open tool beside it (CamCraftLabs#1457). It measures the links, so a
new tool needs no new width. Without JavaScript they wrap.
scripts/site/topbar-test.mjs checks this on each page of the bar.
