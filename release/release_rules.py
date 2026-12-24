"""The CamCraftLabs#376 rules for release workflows, as a checker: `problems(text, plugin)`.

Release workflows publish only from this repository's main: the guard step comes
first after a full checkout, the plugin source repository is fixed, and every job
that can write runs in the `release` environment behind a guarded job. Used by
test_release_guard.py. Original code. The nc-lint release jobs moved from
nclint-release.yml into plugin-release.yml in CamCraftLabs#860.
"""

import glob
import os
import re
import textwrap

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
GUARD = "The tagged commit is on this repository's main"
SOURCE = "Source commit"
SOURCE_REPO = "mkinney/CamCraftLabs"
# CamCraftLabs#1166: a plugin whose code is in another repository, by its release folder. Its workflow
# checks out that repository and CamCraftLabs (the build script and the release tool), and no other.
OTHER_SOURCES = {"solidcraft-nc2sc": "mkinney/nc2sc"}
# The nc-lint release jobs live in the plugin release workflow since CamCraftLabs#860.
NCLINT = os.path.join(ROOT, ".github", "workflows", "plugin-release.yml")
MACHINABILITY = os.path.join(ROOT, "release", "solidcraft-machinability", "repo", ".github", "workflows",
                             "release.yml")


def plugin_workflows():
    return sorted(glob.glob(os.path.join(ROOT, "release", "*", "repo", ".github", "workflows", "release.yml")))


def source_of(path):
    """The repository with the code of the plugin whose release workflow is `path`."""
    return OTHER_SOURCES.get(os.path.relpath(path, os.path.join(ROOT, "release")).split(os.sep)[0], SOURCE_REPO)


def all_workflows():
    return plugin_workflows() + [NCLINT]


def read(path):
    with open(path, encoding="utf-8") as f:
        return f.read()


def code(text):
    """The text without YAML comments: whole comment lines become blank, and a
    ` # ...` at the end of a line is cut off."""
    lines = []
    for line in text.split("\n"):
        if line.lstrip().startswith("#"):
            lines.append("")
        else:
            lines.append(re.sub(r"\s+#.*$", "", line))
    return "\n".join(lines)


def jobs(text):
    """{job name: its text}, for the jobs of a workflow file."""
    body = text[text.index("\njobs:\n") + 1:]
    starts = [(m.group(1), m.start()) for m in re.finditer(r"(?m)^  ([A-Za-z0-9_-]+):\n", body)]
    ends = [s for _, s in starts[1:]] + [len(body)]
    return {name: body[start:end] for (name, start), end in zip(starts, ends)}


def steps(job):
    """The job's steps, each as its own text, in order."""
    at = job.index("    steps:\n")
    body = job[at:]
    starts = [m.start() for m in re.finditer(r"(?m)^      - ", body)]
    return [body[s:e] for s, e in zip(starts, starts[1:] + [len(body)])]


def run_block(step):
    """The shell script of a step's `run: |`."""
    lines = step.split("\n")
    for i, line in enumerate(lines):
        m = re.match(r"^(\s*)run: \|$", line)
        if m:
            indent = len(m.group(1))
            block = []
            for rest in lines[i + 1:]:
                if rest.strip() and len(rest) - len(rest.lstrip()) <= indent:
                    break
                block.append(rest)
            return textwrap.dedent("\n".join(block)).strip() + "\n"
    raise AssertionError(f"no `run: |` in step:\n{step}")


def named(job, name):
    found = [s for s in steps(job) if re.search(rf"(?m)^      - name: {re.escape(name)}$", s)]
    return found[0] if found else None


def needs_of(job):
    """The jobs that a job `needs:`, in the one-line or the block-list form.
    Blank lines and comments inside the block list are skipped."""
    job = code(job)
    m = re.search(r"(?m)^    needs:[ \t]*(.*)$", job)
    if not m:
        return set()
    inline = m.group(1).strip()
    if inline:
        return {n.strip() for n in inline.strip("[]").split(",") if n.strip()}
    names = set()
    for line in job[m.end():].split("\n")[1:]:
        if not line.strip():
            continue
        item = re.match(r"^      - ([A-Za-z0-9_-]+)\s*$", line)
        if not item:
            break
        names.add(item.group(1))
    return names


def checkout_repositories(text):
    """The `repository:` keys of the workflow's steps (comments are not keys)."""
    return re.findall(r"(?m)^\s+repository:\s*(\S.*?)\s*$", code(text))


def can_write(job):
    """A job whose token can write anything: any `<scope>: write`, or `write-all`."""
    return re.search(r"(?m)^\s+([a-z-]+:\s*write|permissions:\s*write-all)\s*$", code(job)) is not None


def problems(text, plugin, source_repo=SOURCE_REPO):
    """Every way a release workflow breaks the #376 rules; empty when it keeps them all. `source_repo`
    is the repository with the plugin's code (source_of)."""
    found = []
    all_jobs = jobs(text)
    guarded = {n for n, j in all_jobs.items() if named(j, GUARD)}
    if not guarded:
        found.append("no guard step")
    for name in guarded:
        order = steps(all_jobs[name])
        # Only the full checkout comes before the guard.
        if order.index(named(all_jobs[name], GUARD)) != 1:
            found.append(f"{name}: the guard is not the second step")
        checkout = order[0]
        if "uses: actions/checkout@" not in checkout or "fetch-depth: 0" not in checkout:
            found.append(f"{name}: the guard does not follow a fetch-depth 0 checkout")
        if "repository:" in code(checkout):
            found.append(f"{name}: the guard checks out another repository")
    writers = [n for n, j in all_jobs.items() if can_write(j)]
    if not writers:
        found.append("no job can write")
    for name in writers:
        job = all_jobs[name]
        if "\n    environment: release\n" not in code(job):
            found.append(f"{name}: writes outside the release environment")
        if name not in guarded and not needs_of(job) & guarded:
            found.append(f"{name}: writes with no guard before it")
    for name, job in all_jobs.items():
        if name not in writers and re.search(r"gh release (create|edit|upload|delete)", code(job)):
            found.append(f"{name}: publishes without write access")
    if plugin:
        build = all_jobs.get("build", "")
        source = named(build, SOURCE) if build else None
        guard = named(build, GUARD) if build else None
        if source is None:
            found.append("build: no source.toml step")
        elif guard is None or steps(build).index(guard) > steps(build).index(source):
            found.append("build: source.toml is read before the guard")
        if "steps.source.outputs.repository" in code(text):
            found.append("the source repository comes from source.toml")
        repos = checkout_repositories(text)
        if not repos or set(repos) != {source_repo, SOURCE_REPO}:
            found.append(f"checkouts of other repositories: {repos}")
    return found
