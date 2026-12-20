#!/usr/bin/env python3
"""Banner hero detail proyek: motif saja tanpa teks (judul tampil sebagai overlay HTML)."""
import importlib.util, json, os, sys

spec = importlib.util.spec_from_file_location("bb", os.path.expanduser("~/workspace/portofolio-rust/work/buat_banner.py"))
# buat_banner menjalankan loop di level modul; salin fungsi yang dibutuhkan saja.
src = open(os.path.expanduser("~/workspace/portofolio-rust/work/buat_banner.py")).read()
head = src.split("def make(")[0]
ns = {}
exec(head, ns)
bg, MOTIFS, m_cube = ns["bg"], ns["MOTIFS"], ns["m_cube"]

OUT = "/tmp/hero-final"
os.makedirs(OUT, exist_ok=True)
data = json.load(open(os.path.expanduser("~/workspace/portofolio-rust/work/projects.json")))
for p in data["projects"]:
    slug = p["slug"]
    img, d = bg()
    MOTIFS.get(slug, m_cube)(d, 880, 320, 170)
    path = os.path.join(OUT, slug + "-hero.jpg")
    img.save(path, "JPEG", quality=88)
    print(path)
