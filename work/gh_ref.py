#!/usr/bin/env python3
"""Ambil repo portofolio PHP user via GitHub API terautentikasi (connector custom.github)."""
import base64, json, os, sys, urllib.request

sys.path.insert(0, "/opt/muse/skills/custom-connector-setup/bin")
from dynamic_credentials import add_surrogate_to_request, read_response_body

CRED = "custom.github"
HOSTS = ["api.github.com"]
API = "https://api.github.com"
OWNER = "Aldi1963"

class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, *args):
        raise RuntimeError("redirect refused")

def api(path):
    req = urllib.request.Request(API + path, headers={
        "Accept": "application/vnd.github+json", "User-Agent": "muse-custom-connector"})
    add_surrogate_to_request(req, CRED, allowed_hosts=HOSTS)
    try:
        with urllib.request.build_opener(NoRedirect()).open(req, timeout=90) as r:
            raw = read_response_body(r)
            return r.status, json.loads(raw.decode()) if raw.strip() else None
    except urllib.error.HTTPError as e:
        return e.code, {"_err": e.read().decode(errors="replace")[:300]}

st, me = api("/user")
print("auth:", st, me.get("login") if isinstance(me, dict) else me)
st, repos = api("/user/repos?per_page=100&sort=updated")
names = [r["name"] for r in repos] if st == 200 else []
print("repos portofolio:", [n for n in names if "portofolio" in n.lower() or "portfolio" in n.lower()])
target = None
for n in names:
    if n.lower().startswith("portofolio") and "rust" not in n.lower():
        target = n
        break
if not target:
    print("TARGET TIDAK KETEMU"); sys.exit(1)
print("target:", target)
st, repo = api(f"/repos/{OWNER}/{target}")
branch = repo.get("default_branch", "main")
print("branch:", branch, "private:", repo.get("private"), "lang:", repo.get("language"))
st, tree = api(f"/repos/{OWNER}/{target}/git/trees/{branch}?recursive=1")
paths = [t["path"] for t in tree.get("tree", []) if t["type"] == "blob"]
print("files:", len(paths))
outdir = os.path.expanduser("~/workspace/portofolio-php-ref")
os.makedirs(outdir, exist_ok=True)
with open(os.path.join(outdir, "_tree.txt"), "w") as f:
    f.write("\n".join(paths))
# unduh file tampilan relevan
import re
want = [p for p in paths if re.search(r"(timeline|pengalaman|experience|skill|about|tentang|portfolio|detail|style|css|home|index)", p, re.I)
        and re.search(r"\.(php|css|js|html)$", p, re.I)]
print("relevan:", want[:40])
for p in want[:40]:
    st, blob = api(f"/repos/{OWNER}/{target}/contents/{p}")
    if st != 200 or not isinstance(blob, dict) or "content" not in blob:
        print("gagal", p, st); continue
    data = base64.b64decode(blob["content"])
    dest = os.path.join(outdir, p)
    os.makedirs(os.path.dirname(dest), exist_ok=True)
    open(dest, "wb").write(data)
    print("unduh", p, len(data))
print("selesai ->", outdir)
