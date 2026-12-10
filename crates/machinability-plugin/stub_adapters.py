"""Stub adapters for the wasm-bindgen imports of the plugin's core module (CamCraftLabs#220).

The STEP reader's dependencies (getrandom through monstertruck) link a few wasm-bindgen host
imports (modules `__wbindgen_placeholder__` and `__wbindgen_externref_xform__`). The analysis
never calls them; the web page gives each one as a function that throws. A SolidCraft component
may import nothing but SolidCraft's interfaces, so `wasm-tools component new` gets, for each such
module, an adapter module (`--adapt NAME=FILE`) whose functions only trap (`unreachable`): a call
would stop the run with a clear trap, never give a wrong answer.

Usage: python3 -I stub_adapters.py <core.wasm> <out dir>
Writes <out dir>/<module>.wat for each wasm-bindgen module and prints one `NAME=FILE` line per
adapter. Fails on an import that is neither SolidCraft's (`craft:`) nor wasm-bindgen's.
Original code; the binary format is the WebAssembly core specification (sections 5.2 and 5.5).
"""
import os
import sys

VALTYPES = {0x7F: "i32", 0x7E: "i64", 0x7D: "f32", 0x7C: "f64", 0x7B: "v128",
            0x70: "funcref", 0x6F: "externref"}
STUBBED = "__wbindgen"
ALLOWED = ("craft:plugin/", "craft:host/")


class WasmError(Exception):
    pass


def _leb(b, i):
    result = shift = 0
    while True:
        if i >= len(b):
            raise WasmError("truncated LEB128 number")
        x = b[i]
        i += 1
        result |= (x & 0x7F) << shift
        shift += 7
        if x < 0x80:
            return result, i


def _name(b, i):
    n, i = _leb(b, i)
    if i + n > len(b):
        raise WasmError("truncated name")
    return b[i:i + n].decode("utf-8"), i + n


def _limits(b, i):
    flag = b[i]
    _, i = _leb(b, i + 1)
    if flag & 1:
        _, i = _leb(b, i)
    return i


def imports(b):
    """The imports of a core module: (module, name, kind, (params, results) or None)."""
    if b[:4] != b"\0asm" or b[4:8] != b"\1\0\0\0":
        raise WasmError("not a core WebAssembly module (version 1)")
    i, types, out = 8, [], []
    while i < len(b):
        sid = b[i]
        size, i = _leb(b, i + 1)
        end = i + size
        if sid == 1:
            count, j = _leb(b, i)
            for _ in range(count):
                if b[j] != 0x60:
                    raise WasmError("a type that is not a function type")
                n, j = _leb(b, j + 1)
                params = [VALTYPES[x] for x in b[j:j + n]]
                j += n
                n, j = _leb(b, j)
                results = [VALTYPES[x] for x in b[j:j + n]]
                j += n
                types.append((params, results))
        elif sid == 2:
            count, j = _leb(b, i)
            for _ in range(count):
                module, j = _name(b, j)
                name, j = _name(b, j)
                kind = b[j]
                j += 1
                sig = None
                if kind == 0:
                    t, j = _leb(b, j)
                    sig = types[t]
                elif kind == 1:
                    j = _limits(b, j + 1)
                elif kind == 2:
                    j = _limits(b, j)
                elif kind == 3:
                    j += 2
                else:
                    raise WasmError(f"import kind {kind}")
                out.append((module, name, kind, sig))
        i = end
    return out


def adapters(b):
    """{module: WAT text} for every wasm-bindgen module the core module imports from."""
    out = {}
    for module, name, kind, sig in imports(b):
        if module.startswith(ALLOWED):
            continue
        if not module.startswith(STUBBED):
            raise WasmError(f"the module imports {module}.{name}, which SolidCraft does not give")
        if kind != 0:
            raise WasmError(f"{module}.{name} is not a function")
        params, results = sig
        out.setdefault(module, []).append(
            f'  (func (export "{name}") (param {" ".join(params)}) (result {" ".join(results)}) unreachable)')
    return {m: "(module\n" + "\n".join(fs) + "\n)\n" for m, fs in out.items()}


def main(argv):
    if len(argv) != 3:
        print("usage: stub_adapters.py <core.wasm> <out dir>", file=sys.stderr)
        return 2
    with open(argv[1], "rb") as f:
        b = f.read()
    try:
        found = adapters(b)
    except WasmError as e:
        print(f"stub_adapters.py: {argv[1]}: {e}", file=sys.stderr)
        return 1
    for module, wat in sorted(found.items()):
        path = os.path.join(argv[2], module + ".wat")
        with open(path, "w", encoding="utf-8") as f:
            f.write(wat)
        print(f"{module}={path}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
