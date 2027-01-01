"""The parameters that SolidCraft's dialog of an entry sends (CamCraftLabs#1631): every field that has a
value, also those that the user left alone. By that the plugins tell the user's run, which they keep, from
the call of a script (crates/plugin-panel/src/call.rs has the same rule). Original code.
"""
import json
import os


def has_value(field):
    """Whether the dialog sends `field` when the user does not touch it."""
    if "x-solidcraft-visible-when" in field:
        return False
    default = field.get("default")
    if default is None:
        return field.get("type") == "boolean"
    listed = field.get("enum", []) + [c.get("const") for c in field.get("oneOf", [])]
    return default != "" or "" in listed


def filled(schema, params):
    """`params` as the dialog of `schema` sends them."""
    fields = schema.get("properties", {}).items()
    return {k: f.get("default", False) for k, f in fields if has_value(f)} | params


def of_entry(package, entry, params):
    """`params` as the dialog of `entry` in the installed `package` sends them."""
    with open(os.path.join(package, "plugin.json"), encoding="utf-8") as f:
        entries = json.load(f)["runtime"]["entries"]
    return filled(next(e for e in entries if e["name"] == entry)["input_schema"], params)
