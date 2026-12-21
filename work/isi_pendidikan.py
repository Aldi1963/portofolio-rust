#!/usr/bin/env python3
"""Tambah 2 entri pendidikan user ke tabel experience (idempoten per judul)."""
import sqlite3, sys

DB = sys.argv[1] if len(sys.argv) > 1 else "/var/lib/portofolio/portfolio.db"
ROWS = [
    # title, company, location, description, type, start, end, current, sort, highlights, tech
    ("S1 Agribisnis — Universitas Terbuka", "Universitas Terbuka (UT) Palangkaraya",
     "Palangkaraya, Kalimantan Tengah",
     "Kuliah **S1 Agribisnis** sambil membangun dan menjalankan produk digital — belajar jarak jauh dengan ritme kerja penuh.",
     "education", "2025", "", 1, 6,
     "Masuk **2025**, kuliah berjalan\nKuliah sambil membangun **produk digital**", ""),
    ("SMK Al Fajar Parenggean — Teknik Komputer & Jaringan (TKJ)", "SMK Al Fajar Parenggean",
     "Parenggean, Kalimantan Tengah",
     "Jurusan **Teknik Komputer dan Jaringan (TKJ)** — fondasi jaringan, perangkat keras, dan dasar pemrograman yang menjadi pijakan karier teknologi.",
     "education", "", "2021", 0, 7,
     "Lulus **2021**\nFondasi **jaringan komputer** & perangkat keras", "Jaringan Komputer"),
]
c = sqlite3.connect(DB)
for r in ROWS:
    ex = c.execute("SELECT id FROM experience WHERE title=?", (r[0],)).fetchone()
    if ex:
        c.execute("""UPDATE experience SET company=?, location=?, description=?, type=?, start_date=?, end_date=?, is_current=?, sort_order=?, highlights=?, technologies=? WHERE id=?""",
                  (r[1], r[2], r[3], r[4], r[5], r[6], r[7], r[8], r[9], r[10], ex[0]))
        print("update", r[0])
    else:
        c.execute("""INSERT INTO experience (title, company, location, description, type, start_date, end_date, is_current, sort_order, highlights, technologies)
                     VALUES (?,?,?,?,?,?,?,?,?,?,?)""", r)
        print("insert", r[0])
c.commit()
for row in c.execute("SELECT id, type, title, start_date, end_date, is_current, sort_order FROM experience ORDER BY sort_order, start_date DESC"):
    print(row)
