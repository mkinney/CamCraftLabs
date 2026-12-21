# Machine limits in the post checker browser form

The [post checker page](https://labs.craftydevs.org/postcheck-web/) accepts travel
endpoints and spindle/feed maxima in decimal notation. An empty field leaves
that limit unchecked. Give both endpoints for each travel axis.

A number too large to represent is refused with a field-specific "must be
finite" message. It cannot silently become an omitted limit when the browser
passes the form to the checker. Negative spindle/feed maxima and reversed
travel endpoints are also refused.

Zero maxima and equal travel endpoints are allowed, as in the Rust library
and command-line tool. For example, set X travel from `0` to `0`, highest
spindle speed `0` and highest feed `0`: a program containing `S1` and a feed
move to `X1` with `F1` produces spindle, travel and feed limit findings when
its units and modes are known. These are user-supplied job limits; the page
provides no machine values of its own.

Build and check the form-to-WebAssembly path locally:

```sh
sh crates/postcheck-web/build.sh target/postcheck-web
node crates/postcheck-web/web/test.mjs target/postcheck-web
```

The numeric contract is shared with the [library and CLI](postcheck.md).
CamCraftLabs#663 remains open for the broader post checker work.
