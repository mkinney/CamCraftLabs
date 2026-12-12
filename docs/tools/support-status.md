# support-status

[All tools](../../README.md#utilities)

Next to the tiers: `data/support/status.toml` holds, for each shipped post, its stage, what is missing and the help asks (air cut, measured part, control check, machine data, manual pages, review), each with what we send, what we need, the time and a safety note. `python3 -I support/ask_message.py <ask id>` prints a ready-to-send message (it sends nothing). The report form and the "I can help" form use pick lists (vendor, model, control, machine type, capabilities, material) with "Other (type it)"; machines that users type become candidates in `data/support/candidates.toml`. The local page filters machines by type, capability, vendor, control, tier, stage and material. The public data names no person. See [`docs/support-status.md`](../support-status.md).
