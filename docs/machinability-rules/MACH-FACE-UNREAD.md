# MACH-FACE-UNREAD

**Check.** a face of the file that the STEP reader cannot read (CamCraftLabs#1630). The other faces are checked, and the finding names this one by its number in the file. Nothing that needs the whole part is given: no score, size, volume, setups, clamping, stock, bar, sheet or other way to make it. The checks run with a hole in place of the face, and again with a flat stand-in a little further in and further out; where the face can be the rest of a hole, also with the whole hole. Only a finding that is the same each time is kept, so nothing in it comes from the stand-in. A check beside the face can be incomplete: a sharp corner between it and a good face is not found. The verdict is "not fully checked", or "impossible" when a finding on the good faces says so, and never "easy". The part is not "Ready to make", and a requirement that nothing on the good faces fails is "Needs review". The buttons that change a part, the page Make it and the mold tools refuse such a file

**Refused.** A file is refused, with an error that names the face, when the boundary of a face is damaged or missing, when an edge does not lie on the faces that were read, or when another face is missing beside the unread one. A face that the STEP library leaves out, with no other fault in the file, still goes without a word: CamCraftLabs#1656

**Severity.** note, no points
