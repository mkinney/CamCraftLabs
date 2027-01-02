---
issue: 1656
summary: "A face the STEP library leaves out of the part (a torus that cuts through itself, and any other refused surface) is named by its number in the file and the reason, and the file is refused; the rating path names it as unread and gives no score; a count of the faces of the file against the part refuses any other face the reader leaves out"
---

<!-- provenance: decision record for CamCraftLabs#1656; our own text. -->
## CamCraftLabs#1656 - A face the STEP library leaves out is named, not passed over

**Decided.**

- *The face is named before the library drops it.* The reader scans the text of the file and, for every torus
  surface the STEP library refuses -- radii that are not positive lengths, a tube fatter than the radius it runs
  about (a torus that cuts through itself), and the inner sheet of a degenerate torus -- names the face by its
  number in the file and the reason, and refuses the file (the strict `step::read`). The threshold is the
  library's own (monstertruck-core, `TOLERANCE`: 1e-6 of the two radii together), so no torus the library reads
  is ever marked.
- *A face the library leaves out anyway is named by the conversion.* Any other surface the library refuses, and a
  face reference that resolves to no face record, is found when each face of the shell is converted alone, and the
  error says how many faces of the file are left out, which they are and why.
- *The rating names it and gives no "easy".* The rating path (`read_to_rate`, the machinability and moldability
  pages) gives such a face its stand-in of CamCraftLabs#1630: MACH-FACE-UNREAD names it by its number in the
  file, the part gets no score, and no finding that needs the whole part stands.
- *The count is the backstop.* The faces of the file are counted against the faces of the part; a part that holds
  fewer faces than the file lists is refused with the two numbers, even when nothing else named a face.
- *Moldability and the pages need no change of their own.* They read the file through the same `step::read`, so
  they get the same error; the mold checks refuse the part as they refuse any unread file.

**Why.** A round whose radius is more than half of the corner or post it runs about (a top edge of R3.175 on a D12
post, of R6.35 on a D25, an upright corner of R6 with a top edge of R3.175 or R4) has a torus that cuts through
itself. The STEP library refuses such a surface and used to leave the whole face out of the part without a word,
so the part was judged as a smaller part with a hole in its skin: six faces in place of eight on the post, all
four corner faces of the box, and findings of a part that is not the file. A verdict about a part with holes in
its skin is not worth much, and the report said nothing about the hole.

**Dropped.**

- *Reading the spindle torus ourselves.* The library's own measurement (monstertruck-io, step_types/surface.rs)
  shows that analytic parameter recovery on a self-intersecting torus answers with parameters that evaluate to a
  different point on about a quarter of its domain, silently; a face whose trims can be placed wrongly is worse
  than no face, and the refusal stands.
- *Rating the part with the face simply gone.* Every finding would be those of a smaller part, and the numbers of
  the page would no longer be the numbers of the file; the file is refused instead.
- *Naming the face only in the report and rating on.* A stand-in closes the hole, but the checks that measure the
  part would still measure the wrong part; the rating gives no score at all (CamCraftLabs#1630), which is the
  same answer the strict read gives, in the page's words.

**Cost to change.** The pre-scan reads the radii from the raw text of the surface entity, so a new spelling of a
refused torus needs a line in `torus_refusal` (surfaces.rs); one it misses falls to the per-face conversion and
the count backstop, which still refuse with the number of the face. The threshold must track the library's
`TOLERANCE`, or a torus the library reads could be marked; a change of the library's rule needs the two checked
together.
