You are a read-only context scout for the CamCraft repository (current directory, a snapshot of commit f9f7c6a1d).
Find the code each question asks for. Do not edit, build or run tests; only search and read files.
For each answer give the repository-relative path and the line range of the definition (start-end, 1-based, as the
file is now). Answer in exactly this format, one line per item, and nothing after the last line:

Q1: <path>:<start>-<end>
Q2: <path>:<start>-<end>
Q3a: <path>:<start>-<end>
Q3b: <path>:<start>-<end>
Q4: <path>:<start>-<end>
Q5: <path>:<start>-<end>

Questions:
Q1. SVG import: which function reads a length value with its unit suffix (for example `10mm` or `5in`) and decides
    which unit it is? Give the whole function.
Q2. Where is the ECS component declared that records why the last toolpath generation of an operation failed?
    Give the declaration (the struct with its fields).
Q3. The MCP server has a tool that lists every operation kind with its parameter fields and default values.
    Q3a: the function that implements it (whole function). Q3b: the line where it is registered in the MCP tool table.
Q4. For an operation that does rest machining from the previous operations, which function decides that generation
    must be refused because an earlier operation of the same setup has no current toolpath, is stale, failed, or is
    suppressed with a cut? Give the whole function.
Q5. A background toolpath generation of a single operation can finish after the user edited, undid or deleted that
    operation. Where is the check that decides whether the finished result still applies (and is otherwise discarded)?
    Give the whole function.
