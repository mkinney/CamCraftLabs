---
issue: 1630
summary: "Machinability rates a part with a face that its STEP reader cannot read: a flat stand-in of the kind `unread` closes the part, the finding MACH-FACE-UNREAD names the face, the part is never ready to make, and all that changes, plans or molds a part still refuses the file"
---

<!-- provenance: decision record for CamCraftLabs#1630; our own text. -->
## CamCraftLabs#1630 - One face that cannot be read

**Decided.**

- *The rating goes on.* The machinability page and the plugin's rating read a part with `step::read_to_rate`. A face that
  cannot be read gets a flat stand-in over its boundary, so that the part stays closed for the rays and for the volume.
- *Nothing is said about its shape.* Findings that name the stand-in are left out, and the finding MACH-FACE-UNREAD (a
  note, no points) names the face and says that it is not checked.
- *It cannot pass as good.* The plugin never answers "Ready to make" for such a part, but "Not ready: check
  incomplete". A part with no face that can be read is still an error.
- *What acts on the part refuses it.* The fixes, the jaws, the page Make it and Moldability read with the strict
  `step::read`, or ask for every face first, and name the face in the refusal. A mold is made from every face.
- *The data format.* `Face.kind` of the B-rep facts has one more word, `unread`. Only `read_to_rate` writes it.

**Why.** A rating is advice about many faces, and one bad face took all of it away. A tool path, a jaw or a mold is
made from the faces, so there a missing one is a wrong part.

**Dropped.** To leave the face out: the part is then open, and rays and volume are wrong for the other faces. To take
points for it: it is no fault of the part. Stand-ins in Moldability: draft and parting need the true face.

**Cost to change.** The stand-in is `crates/machinability-web/src/stand_in.rs`, and what the analysis does with it is
`crates/machinability/src/unread.rs`.
