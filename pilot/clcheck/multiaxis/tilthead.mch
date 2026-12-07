{
  "general": { "model": "TILT-HEAD (CamCraftLabs#23 sample)", "kind": "mill",
    "description": "Own, invented tilt-head machine for the cl-check multi-axis tests: A about X carries B about Y carries the head. Same grammar as CamCraft's .mch; no real machine." },
  "kinematics": { "default": {
    "units": { "length": "mm", "angle": "degrees" },
    "parts": [
      { "id": "base", "name": "table", "type": "table", "parts": [
        { "id": "crl", "name": "X", "type": "linear", "parts": [
          { "id": "sld", "name": "Y", "type": "linear" } ] },
        { "id": "col", "name": "Z", "type": "linear", "parts": [
          { "id": "tla", "name": "A", "type": "rotary", "axis": [1.0, 0.0, 0.0], "parts": [
            { "id": "tlb", "name": "B", "type": "rotary", "axis": [0.0, 1.0, 0.0], "parts": [
              { "id": "hed", "name": "head", "type": "head" } ] } ] } ] } ] } ] } },
  "controller": { "rtcp": true }
}
