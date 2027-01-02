"""The note of the rows that a design's own earlier check left in its panel (CamCraftLabs#1597), for the fuel
runs of both plugins (plugin_listener.py here, listener_check.py of the Moldability plugin): another design
that had a check of its own costs the listener more than one that was never drawn. Original code.

The note is crates/plugin-panel/src/unchecked.rs `note`: for each design a hash of its id and how many rows it
has in each table, with `;` between two designs.
"""
import json
import os

KEY = "drawn_rows"
# How many rows more the other design has than the checked one, in each table that has rows: those are the
# rows that only its own note names.
MORE = 3


def head(design):
    """The hash of the id `design` (FNV-1a with 64 bits, as unchecked.rs `head`)."""
    h = 0xCBF29CE484222325
    for b in design.encode("utf-8"):
        h = (h ^ b) * 0x100000001B3 % 2**64
    return f"{h:016x}"


def checked_before(settings, pid, design="another-design", longest=None):
    """Notes in the user settings of plugin `pid` under `settings` that `design` was checked before the part
    whose check is kept there, with MORE rows, and `longest` in the table with the most (CamCraftLabs#1600).
    Gives the problems."""
    path = os.path.join(settings, "plugin-user-data", f"{pid}.json")
    with open(path, encoding="utf-8") as f:
        data = json.load(f)
    own = str(data.get(KEY) or "").split(";")[-1].split()
    if len(own) < 2 or not any(int(n) for n in own[1:]):
        return [f"the check noted no rows of its panel: {data.get(KEY)!r}"]
    rows = [str(int(n) + MORE if int(n) else 0) for n in own[1:]]
    if longest:
        rows[max(range(len(rows)), key=lambda k: int(rows[k]))] = str(longest)
    data[KEY] = ";".join([" ".join([head(design)] + rows), " ".join(own)])
    with open(path, "w", encoding="utf-8") as f:
        json.dump(data, f, ensure_ascii=False)
    return []
