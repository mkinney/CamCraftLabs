"""The LABS-TP1 profile: a rounded rectangle as a minimal ASCII DXF, and the checks
on the part definition.

Provenance: our own tool for CamCraftLabs#105. The DXF is the ASCII subset CamCraft's
importer reads (LINE and ARC entities, group-coded pairs), written from the public
DXF structure; no drawing of any other product is read or copied. The profile is
centred on the origin because CamCraft places a DXF profile at the stock origin and
the stock is centred, so the part comes out centred with its margins from G54.
Python 3.11+, standard library only.
"""

import tomllib

# The two unit readings of every paired number must agree to this (mm vs inch x 25.4).
UNIT_TOL_MM = 0.001


class PartError(Exception):
    pass


def load_part(path):
    with open(path, "rb") as f:
        return tomllib.load(f)


def check_units(part):
    """Every paired mm/inch number agrees, and the derived numbers are right. Raises PartError."""
    problems = []

    def pair(name, mm, inch):
        if abs(mm - inch * 25.4) > UNIT_TOL_MM:
            problems.append(f"{name}: {mm} mm != {inch} in x 25.4")

    stock, tool = part["stock"], part["tool"]
    for axis, a, b in zip("XYZ", stock["mm"], stock["inch"]):
        pair(f"stock {axis}", a, b)
    for axis, a, b in zip("xyz", stock["min_mm"], stock["min_inch"]):
        pair(f"stock min {axis}", a, b)
    pair("tool diameter", tool["diameter_mm"], tool["diameter_inch"])
    prof = part["profile"]
    pair("profile length", prof["length_mm"], prof["length_inch"])
    pair("profile width", prof["width_mm"], prof["width_inch"])
    pair("corner radius", prof["corner_radius_mm"], prof["corner_radius_inch"])
    face, contour, bore = part["face"], part["contour"], part["bore"]
    pair("face depth", face["depth_mm"], face["depth_inch"])
    pair("contour depth", contour["depth_mm"], contour["depth_inch"])
    pair("bore diameter", bore["diameter_mm"], bore["diameter_inch"])
    pair("bore depth", bore["depth_mm"], bore["depth_inch"])
    pair("helix pitch", bore["helix_pitch_mm"], bore["helix_pitch_inch"])
    # The part must fit the stock with the profile centred, and the bore must fit
    # the profile with a wall, and nothing may cut through the stock.
    wall = (prof["width_mm"] - bore["diameter_mm"]) / 2
    if wall <= tool["diameter_mm"] / 2:
        problems.append(f"the bore leaves no wall to the profile ({wall} mm)")
    if contour["depth_mm"] + face["depth_mm"] >= stock["min_mm"][2]:
        problems.append("the cuts would go through the least stock")
    # The helix must stay under the 15 degrees CamCraft allows for a bore entry.
    import math
    helix_r = (bore["diameter_mm"] - tool["diameter_mm"]) / 2
    if helix_r <= 0:
        problems.append("the bore is not wider than the tool; no helix fits")
    else:
        angle = math.degrees(math.atan2(bore["helix_pitch_mm"], 2 * math.pi * helix_r))
        if angle > 15.0:
            problems.append(f"the helix descends at {angle:.1f} degrees, over 15")
    if problems:
        raise PartError("; ".join(problems))


def dxf_profile(part):
    """The profile DXF text: the rounded rectangle, centred on the origin, in mm."""
    prof = part["profile"]
    w, h, r = prof["length_mm"], prof["width_mm"], prof["corner_radius_mm"]
    x0, y0 = -w / 2, -h / 2
    lines = []

    def pair(code, value):
        lines.append(str(code))
        lines.append(str(value))

    def line(ax, ay, bx, by):
        pair(0, "LINE"); pair(8, "0"); pair(10, ax); pair(20, ay); pair(30, 0.0)
        pair(11, bx); pair(21, by); pair(31, 0.0)

    def arc(cx, cy, a1, a2):
        pair(0, "ARC"); pair(8, "0"); pair(10, cx); pair(20, cy); pair(30, 0.0)
        pair(40, r); pair(50, a1); pair(51, a2)

    pair(0, "SECTION"); pair(2, "ENTITIES")
    line(x0 + r, y0, x0 + w - r, y0)          # bottom
    arc(x0 + w - r, y0 + r, 270, 360)         # bottom-right
    line(x0 + w, y0 + r, x0 + w, y0 + h - r)  # right
    arc(x0 + w - r, y0 + h - r, 0, 90)        # top-right
    line(x0 + w - r, y0 + h, x0 + r, y0 + h)  # top
    arc(x0 + r, y0 + h - r, 90, 180)          # top-left
    line(x0, y0 + h - r, x0, y0 + r)          # left
    arc(x0 + r, y0 + r, 180, 270)             # bottom-left
    pair(0, "ENDSEC"); pair(0, "EOF")
    return "\n".join(lines) + "\n"
