## CamCraftLabs#540 - an older commit's Pages deploy does not replace a newer one

**Decided.** The `pages` job of `ci.yml` keeps every waiting run of its concurrency group (`queue: max`, still one at a time, a running deploy never cancelled). Its first step after the checkout asks GitHub for the head of `main`, or of the pull request (`git/ref/heads/main`, `git/ref/pull/<N>/head`, with the job's read-only token). Every later step runs only when that head is the commit of the run. An older run ends green with a notice. A lookup that fails, or gives no commit, fails the job and deploys nothing.

**Why.** A group without `queue: max` holds one waiting run, and a later arrival replaces it. The runs arrive in the order in which their `site` jobs end, so on 2026-12-14 the run of `4606d8d4` replaced the waiting run of `113b44e7`, the newer commit, and production kept the older build. The head check alone is not enough, because the newer run is already cancelled when the older one arrives. The queue alone is not enough, because the older run would then deploy after the newer one.

**Dropped.** No concurrency group (two deploys at once, and the last to end wins). `cancel-in-progress: true` (the same order problem, and it cuts a running deploy). Comparing with the commit that the live site serves (it needs the git history, and a site that does not answer leaves no commit to compare). A separate workflow on `workflow_run` (it cannot be tried on its own pull request).

**Limits.** If the `site` job of the newest commit fails, or a push to `main` starts no CI run, the older runs still skip and the site keeps the build it has until a newer commit passes. A re-run of an older run does not roll the site back; revert on `main` or use the Cloudflare dashboard. GitHub holds at most 100 waiting runs in a group.

**Cost to change.** The step `newest`, its `if:` on the later steps, `queue: max`, and `scripts/site/test_pages_order.py`.
