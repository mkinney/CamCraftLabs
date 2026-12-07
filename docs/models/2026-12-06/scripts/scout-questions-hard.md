You are a read-only context scout for the CamCraft repository (current directory, a snapshot of commit f9f7c6a1d).
Find the code each question asks for. The questions describe behaviour; they do not name the symbols. Do not edit,
build or run tests; only search and read files. For each answer give the repository-relative path and the line range
(start-end, 1-based, as the file is now). Answer in exactly this format, one line per item, and nothing after the last line:

Q1a: <path>:<start>-<end>
Q1b: <path>:<start>-<end>
Q2: <path>:<start>-<end>
Q3: <path>:<start>-<end>
Q4: <path>:<start>-<end>
Q5: <path>:<start>-<end>

Questions:
Q1. When a toolpath generation fails, an undoable command stores a record of the failure on the operation.
    Q1a: the constructor of that command that refuses to store a record when the operation's inputs changed while
    it was generating (whole function). Q1b: the function that undoes that command (whole function).
Q2. When the program is posted, where is the check that refuses an operation whose last generation failed - the
    match arm that builds that error message? Give the arm.
Q3. Where is an operation's status (no toolpath / up to date / stale / failed) computed from its cache, its stamp
    and the live world? Give the whole function.
Q4. Where is the single order of all operations across setups (the order the program runs in) computed?
    Give the whole function.
Q5. SVG import: where is a length inside the drawing converted to user units, with absolute units converted at 96 px
    per inch and percent or font-relative lengths refused? Give the whole function.
