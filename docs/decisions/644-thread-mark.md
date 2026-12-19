---
issue: 644
summary: "molded threads are marked (`--thread`, MCP and plugin `threads`); a marked face is not judged as an undercut or for draft"
---

# CamCraftLabs#644: molded threads are marked by the user

Critical because it adds a check input that others depend on (CLI `--thread`, MCP `threads`,
plugin field `threads`) and because a mark hides other findings on its faces.

- **Mark, not detection.** The issue allows a user mark when helices are not reliable. A thread is
  `faces:pitch`. Every marked face must be a joined piece of one cylinder (same axis, radius and
  side), so that a mixed mark cannot hide an internal thread; it gives the axis and internal or
  external. The thread takes the marked faces and the other pieces of the cylinder around the same
  length, not a plain length before or after them. The parting plane is judged at both ends of
  that length. Pages: read in the library pass of CamCraftLabs#647 that filed the issue.
- **A marked face is not judged as an undercut or for draft.** MOLD-THREAD names its mold action
  instead. A wrong mark can therefore hide a real undercut on that cylinder; every internal thread
  and every external thread off the parting line still gets a costly MOLD-THREAD finding, and only
  an external thread on the parting line gets none.
- **No plain stop** is read as: the marked cylinder shares an edge with a flat face square to its
  axis. A threaded length must be its own face to pass.
- **`mold make`** refuses a thread that needs a slide or a core, as it refuses a side action.
- **The web page** takes no mark and does not list the rule as checked.
