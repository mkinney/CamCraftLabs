---
issue: 1675
summary: "The Buster Beagle vise kit is a press entry of its own, and its `about 2 tons` is held as 2 US tons, 1.8 t"
---

## CamCraftLabs#1675 - Limits that hold only with an accessory, and an unnamed ton

**Decided.** The MK3 and the MK4 each have a second entry, "with the pneumatic vise kit", and the MK4 a
third one, "with the chamber extension". The clamp force and the largest mold are only in the entries with
the kit. The plain entries keep both open (OPEN-972-PRESS-LIMITS).

The maker's page says around 2 tons and does not say which ton. It is read as the US ton, the smallest
(907.18 kg), and held as `1.8 t`, rounded down. The words of the value keep the maker's "about 2 tons" and
say how it was read.

There is no entry for the MK4 with both the extension and the kit: the maker says that the vise fits the MK3
frame, and that the extension needs changes to that frame. No source says that the kit fits the changed frame.

**Why.** MOLD-CLAMP and MOLD-SIZE pass a mold that is under the limit. A limit in the plain entry would pass a
mold for a press with a drill press vise, for which no source gives a force. An entry of its own needs no new
field, and the choice, the page, the README and the findings all name the kit.

With `2 t` a mold that needs 1.9 t would pass, although 2 US tons are 1.81 t.

**Dropped.** One entry with a second clamp field: the check reads one clamp, and a reader of the other would
have to be built in every caller. A force worked out from the cylinder's bore and an air pressure: the
sources give no pressure. Sizes measured in the pictures of the build plan.

**Cost to change.** A source that names the ton changes one number in two files. If a press gets more
accessories, entries multiply, and a field for accessories is then the better form.
