"""The DreamHost redirect of CamCraftLabs#338 in a real Apache 2.4 (Docker image httpd:2.4), in CI.

Provenance: our own test over the official httpd image (its stock httpd.conf, with the labs folder
allowed to use .htaccess for FileInfo, as a shared host allows it).

    python3 -I scripts/site/redirect_apache.py

A labs folder served at /camcraft/labs/ holds scripts/site/htaccess-redirect as its .htaccess. Every
old address (the folder with and without its slash, a tool, a tool's examples, a page) must answer
301 to the same path under https://labs.craftydevs.org/, and an address outside the labs folder
must not be redirected. Needs docker; exit 1 on a failed check.
"""

import re
import shutil
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.request
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import redirect_check as rc  # noqa: E402

IMAGE = "httpd:2.4"
NEW = "https://labs.craftydevs.org/"
PATHS = [".", "machinability/", "machinability/examples/", "machinability/examples/sharp_corner.html",
         "machinability/style.css", "support/", "nclint-web/"]


def allow_fileinfo(conf: str) -> str:
    """The stock httpd.conf with AllowOverride FileInfo for the htdocs folder."""
    new, n = re.subn(
        r'(<Directory "/usr/local/apache2/htdocs">.*?)AllowOverride None', r"\1AllowOverride FileInfo", conf, count=1, flags=re.S
    )
    if n != 1:
        raise RuntimeError("the stock httpd.conf has no 'AllowOverride None' for htdocs")
    return new


def docker(*args: str) -> str:
    return subprocess.run(["docker", *args], check=True, capture_output=True, text=True).stdout.strip()


def status_of(url: str) -> int:
    try:
        with urllib.request.urlopen(url, timeout=5) as r:
            return r.status
    except urllib.error.HTTPError as e:
        e.close()
        return e.code
    except (urllib.error.URLError, OSError):
        return 0


def main() -> int:
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        labs = root / "htdocs" / "camcraft" / "labs"
        (labs / "machinability" / "examples").mkdir(parents=True)
        (labs / "machinability" / "index.html").write_text("old page")
        (root / "htdocs" / "camcraft" / "status").mkdir(parents=True)
        (root / "htdocs" / "camcraft" / "status" / "index.html").write_text("status")
        shutil.copyfile(HERE / "htaccess-redirect", labs / ".htaccess")
        conf = root / "httpd.conf"
        conf.write_text(allow_fileinfo(docker("run", "--rm", IMAGE, "cat", "/usr/local/apache2/conf/httpd.conf")))
        cid = docker(
            "run", "-d", "--rm", "-p", "127.0.0.1::80",
            "-v", f"{conf}:/usr/local/apache2/conf/httpd.conf:ro",
            "-v", f"{root / 'htdocs'}:/usr/local/apache2/htdocs:ro",
            IMAGE,
        )
        try:
            port = docker("port", cid, "80/tcp").splitlines()[0].rsplit(":", 1)[1]
            host = f"http://127.0.0.1:{port}"
            for _ in range(60):
                if status_of(f"{host}/camcraft/status/"):
                    break
                time.sleep(0.5)
            bad = rc.moved(f"{host}/camcraft/labs/", NEW, PATHS)
            # Without the slash: the folder itself goes to the new root.
            s, loc = rc.answer(f"{host}/camcraft/labs", follow=False)
            if (s, loc) != (301, NEW):
                bad.append(f"/camcraft/labs: HTTP {s} to '{loc}', want 301 to {NEW}")
            print(f"{'ok  ' if (s, loc) == (301, NEW) else 'FAIL'} {s} {host}/camcraft/labs -> {loc or '-'}")
            outside = status_of(f"{host}/camcraft/status/")
            if outside != 200:
                bad.append(f"/camcraft/status/: HTTP {outside}, want 200 (outside the labs folder: no redirect)")
            print(f"{'ok  ' if outside == 200 else 'FAIL'} {outside} {host}/camcraft/status/ (not redirected)")
        finally:
            subprocess.run(["docker", "logs", cid], check=False)
            subprocess.run(["docker", "stop", cid], check=False, capture_output=True)
    for b in bad:
        print(f"redirect_apache: {b}", file=sys.stderr)
    print("redirect_apache: " + ("FAILED" if bad else "ok"))
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
