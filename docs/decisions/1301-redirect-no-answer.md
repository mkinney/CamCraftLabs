---
issue: 1301
summary: "the redirect job of labs-site takes the redirect down only on a wrong HTTP answer of an old address; when the old host gives no answer the redirect stays and the job is red"
---

## CamCraftLabs#1301 - Site deploy: no answer from the old host is not a bad redirect

**Decided.** After the upload of the redirect, `redirect_check.py moved` ends with 3 when no old address gave a wrong HTTP answer and at least one gave none. `labs-site.yml` then leaves the redirect up, and the job is red. A wrong answer starts the way back as before, also when an address gave one in the first pass and no answer in the second. A check that breaks starts it too.

**Why.** On 2026-12-25 two runs in a row (51756318460 and 51756926667) uploaded the redirect, got `timed out` for all nine addresses in both passes, and put the cache rules back. During the second run two of the addresses answered 301 from another network; after it, they served the old copy of the site. The way back is there for a host that refuses the rule, and such a host answers 500.

**Dropped.** *A green job with a warning*: nobody would see that the redirect was not checked. *More or longer passes*: both passes together took nine minutes in the second run and got nothing. *No upload when the file on the server is the same already*: the job would have to read from the server too.

**Cost to change.** The exit code is in `redirect_check.py` (`NO_ANSWER`) and in two conditions of `labs-site.yml`; a test compares them.
