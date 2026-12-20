# Portofolio Rust 🦀

Website portofolio pribadi yang ditulis ulang dalam **Rust** — satu binary ringan,
database **SQLite** (satu file), tanpa PHP/MySQL/framework berat.
Versi Rust dari website portofolio PHP + MySQL sebelumnya, dengan fitur inti yang sama.

## Kenapa ringan?

- **Satu binary** — tidak perlu web server terpisah, PHP-FPM, atau MySQL.
- **SQLite** — database cukup satu file `portfolio.db`, dibuat & di-seed otomatis saat pertama jalan.
- **CSS/JS tertanam** di binary, tanpa build step frontend.
- Dependensi minimal: `tiny_http`, `rusqlite`, `pulldown-cmark`, `argon2`, `rand`.

## Fitur

### Publik
- Beranda: hero + animasi typing, statistik, proyek pilihan, skill, testimoni, blog terbaru
- Tentang: bio, skill, timeline pengalaman & pendidikan
- Portofolio: grid + filter kategori + halaman detail
- Blog: daftar + pencarian + filter kategori, detail (Markdown/HTML), komentar dengan moderasi
- Layanan: kartu harga + FAQ
- Kontak: form → masuk ke inbox admin (honeypot anti-spam)
- Newsletter, tombol WhatsApp melayang, dark/light mode
- SEO: meta/OG tags, `sitemap.xml`, `robots.txt`, RSS `feed.xml`

### Admin (`/admin`)
- Login aman: password Argon2, sesi cookie HttpOnly, CSRF, kunci akun setelah 5x gagal
- Dashboard: ringkasan konten, pesan belum dibaca, pengunjung
- CRUD: Proyek, Blog, Kategori, Layanan, Testimoni, Skill, Pengalaman, FAQ
- Inbox pesan kontak, moderasi komentar
- Pengaturan situs (identitas, hero, sosial, WhatsApp, mode maintenance)
- Ganti password

## Cara Menjalankan

Butuh [Rust](https://rustup.rs) untuk build:

```bash
cargo build --release
./target/release/portofolio-rust
# buka http://localhost:8080
```

Saat pertama jalan, database dibuat otomatis lengkap dengan data contoh.
Login admin default: `admin` / `admin123` — **segera ganti** lewat menu
*Ganti Password*, atau tentukan sejak awal lewat environment variable.

### Konfigurasi (environment variable)

| Variable         | Default        | Keterangan                                   |
|------------------|----------------|----------------------------------------------|
| `PORT`           | `8080`         | Port HTTP                                    |
| `DATABASE_PATH`  | `portfolio.db` | Lokasi file SQLite                           |
| `ADMIN_USERNAME` | `admin`        | Username admin (hanya saat seed pertama)     |
| `ADMIN_PASSWORD` | `admin123`     | Password admin (hanya saat seed pertama)     |

Contoh production di belakang reverse proxy (nginx/Caddy/Cloudflare Tunnel):

```bash
PORT=8080 DATABASE_PATH=/var/lib/portofolio/portfolio.db \
ADMIN_PASSWORD='password-kuat' ./portofolio-rust
```

File gambar yang ditaruh di folder `uploads/` bisa diakses lewat `/uploads/namafile.jpg`
(thumbnail proyek/blog cukup diisi URL gambar).

## Struktur Kode

```
src/
  main.rs    # server HTTP, routing, handler publik & admin
  views.rs   # halaman publik (HTML)
  admin.rs   # dashboard + CRUD generik + pengaturan
  db.rs      # skema SQLite + seed data awal
  auth.rs    # password Argon2 + sesi
  util.rs    # escape HTML, slug, form parsing, tanggal, Markdown
  style.rs   # CSS tema oranye (dark/light)
```

## Lisensi

MIT
