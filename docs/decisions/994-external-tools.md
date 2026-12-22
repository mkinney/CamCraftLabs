---
issue: 994
summary: "External site tools use validated HTTPS destinations and independent registry fragments"
---

## CamCraftLabs#994 - external tool navigation

**Decided.** Tool entries may carry an absolute HTTPS `url`. Both tools.toml
and independent tools.d/*.toml fragments use this field. The index and shared
bar link to that address without requiring a local page. External entries
without a README row supply their own `description`. Fragments are inserted
before support; translations follows the tools and precedes support.

**Why.** The owner's nc2sc tool has its own site and repository. The site
checker accepts only exact registered external anchor destinations; other
links and external scripts retain their existing restrictions. The registry
rejects credentials, whitespace, missing hosts and invalid ports. A separate
nc2sc fragment follows the repository's no-shared-lists rule.

**Dropped.** A local placeholder would hide the tool's independent location.
Allowing the entire external host would permit unrelated destinations.

**Cost to change.** Consumers of the registry must preserve URL validation
and distinguish external destinations from local tool IDs. Publication still
uses the existing maintainer-controlled build and deployment process.
