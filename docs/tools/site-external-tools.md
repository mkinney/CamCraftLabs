# External tools on the evaluation site

The site registry accepts `url = "https://example.org/tool/"` on a web tool
in scripts/site/tools.toml or an independent scripts/site/tools.d/*.toml file.
The destination must be HTTPS, with a host and no credentials or whitespace.
The index and shared top bar use this address instead of a local page.

New tools use an independent fragment. Include `id`, `row`, `group`, `web`,
`url`, `description` and `issues`, as in tools.d/nc2sc.toml. `label` controls
the top bar text. The description is used when no README utility row exists.
The checker permits only the registered destination as an anchor, never an
external script or arbitrary links on the same host.

`short = true` also gives the tool the address `<site>/<id>/`: a small static
page that sends the browser on to `url` without a script and has a link there
(scripts/site/short_address.py). The checker allows the refresh tag on that page
only, and only to the registered address.

The top bar puts external tools and translations before support. The docs
index marks translations as the current page; nested docs mark the section.
The existing phone layout folds the links into the Tools button with JavaScript
and wraps them without JavaScript.
