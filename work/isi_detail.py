#!/usr/bin/env python3
"""Isi field studi kasus (role, status, problem, solution, features, results, gallery)
untuk 18 proyek portofolio. Semua isi dari fakta nyata (isi_konten.py + catatan kerja).
Galeri hanya diisi bila screenshot asli tersedia."""
import sqlite3, sys

DB = sys.argv[1] if len(sys.argv) > 1 else "/var/lib/portofolio/portfolio.db"

# slug: (role, status, problem, solution, features[], results, gallery[])
D = {
"clipku-market-clidi-net": (
 "Full-stack — solo", "Live",
 "Seller produk digital butuh tempat berjualan yang aman: stok unik (lisensi, voucher, akun) tidak boleh terjual dua kali, pembayaran harus terbukti lunas, dan uang seller harus tercatat rapi. Marketplace umum tidak menangani pengiriman produk digital instan dan kepercayaan stok seperti ini.",
 "Saya membangun marketplace multi-seller dengan stok terenkripsi AES-256-GCM + HMAC anti-duplikat, checkout memakai row locking `FOR UPDATE SKIP LOCKED` agar satu stok tidak pernah terjual dua kali, dan seluruh uang dicatat di ledger double-entry bilangan bulat rupiah yang hanya dikoreksi lewat reversal. Pembayaran QRIS diverifikasi ulang ke provider di sisi server sebelum pesanan dinyatakan lunas — frontend tidak pernah dipercaya soal status bayar.",
 ["Toko seller multi-varian dengan stok per varian daun dan pengiriman instan",
  "Pembayaran QRIS + Saldo pembeli global, refund masuk Saldo",
  "Biaya Platform 3% berplafon Rp20.000, dipotong dari hasil seller",
  "Produk platform otomatis: token boost dan video AI dengan harga snapshot",
  "Bot Telegram + Mini App: transaksi tanpa daftar akun",
  "Verified Toko, review pembeli, dan tombol Pesanan Diterima",
  "Panel admin & seller lengkap: analitik, SLA, digest harian"],
 "Live publik sejak 17 Desember 2026. Uji pembayaran QRIS dan refund nyata lulus ujung ke ujung (pesanan terkirim otomatis, ledger seimbang). Backup offsite harian dan restore drill mingguan berjalan; audit keamanan berlapis menemukan 476 temuan verifikasi resmi yang ditangani per paket perbaikan.",
 ["/uploads/galeri-clidi-beranda.jpg", "/uploads/galeri-clidi-checkout.jpg",
  "/uploads/galeri-clidi-seller.jpg", "/uploads/galeri-clidi-admin.jpg"]),
"duitusaha": (
 "Android & backend — solo", "Live",
 "UMKM mencatat kasir, stok, dan utang-piutang di banyak tempat terpisah, dan kasir sering berhenti hanya karena internet mati. Aplikasi keuangan yang ada umumnya berbayar dan tidak dirancang untuk kondisi toko kecil di Indonesia.",
 "DuitUsaha menggabungkan kasir/POS, pembukuan, stok, utang-piutang, dan PPOB dalam satu aplikasi offline-first: transaksi tersimpan lokal dengan kunci idempotensi lalu tersinkron aman tanpa dobel saat internet kembali. Seluruh sistem memakai rupiah dan zona waktu Asia/Jakarta, dengan API dan panel admin terpisah untuk Android dan Windows.",
 ["Kasir/POS multi-cabang yang tetap jalan offline",
  "Pembukuan, stok, dan utang-piutang dalam satu aplikasi",
  "PPOB & top-up game terintegrasi Digiflazz",
  "OTP WhatsApp untuk keamanan akun dan pengingat utang otomatis",
  "Mode offline-first dengan sinkronisasi anti-dobel",
  "Panel admin untuk mengelola menu PPOB/Kasir dan tenant"],
 "Dipakai tenant UMKM untuk kasir dan transaksi PPOB harian. Fitur hapus akun ber-OTP WhatsApp live sejak November 2026; monorepo berisi aplikasi Android (Kotlin/Jetpack Compose), Windows, API, dan panel admin.",
 []),
"wagataway": (
 "Backend — solo", "Live",
 "Aplikasi Clipku butuh mengirim OTP dan notifikasi transaksi lewat WhatsApp tanpa bergantung pada layanan pihak ketiga per pesan yang mahal dan tidak bisa dikendalikan.",
 "Server Go yang di-hosting sendiri mengelola sesi perangkat WhatsApp Web, antrean kirim, API key per aplikasi, dan panel admin untuk memantau perangkat serta langganan. Kodenya terbuka sebagai repo publik wblash (MIT) dengan hardening fail-closed: secret wajib dari environment, tidak ada fallback diam-diam.",
 ["Sesi multi-perangkat WhatsApp Web dengan antrean kirim",
  "API key per aplikasi dan panel admin perangkat",
  "Kirim OTP, notifikasi transaksi, dan pengingat otomatis",
  "Hardening fail-closed: secret wajib dari environment",
  "Open source (MIT) sebagai repo wblash"],
 "Menjadi kanal OTP dan pengingat utang DuitUsaha serta kanal notifikasi cadangan marketplace clidi.net. Berjalan 24/7 di server sendiri dengan pemulihan tunnel otomatis.",
 ["/uploads/galeri-wagataway.jpg"]),
"clipku-pay": (
 "Backend — solo", "Live",
 "Marketplace dan aplikasi UMKM butuh menerima pembayaran QRIS dengan bukti lunas yang bisa dipercaya — bukan sekadar klaim dari halaman pembayaran — lengkap dengan refund dan rekonsiliasi merchant.",
 "Payment gateway QRIS: merchant membuat transaksi lewat API, pembeli membayar di halaman bayar, dan status lunas hanya diakui setelah verifikasi ulang ke provider di sisi server. Sistem menangani invoice QR EMV, webhook bertanda tangan HMAC, refund ke sumber dana, pemisahan fee gateway dan biaya platform, serta panel merchant untuk API key dan penarikan dana.",
 ["Invoice QRIS dengan QR EMV dan halaman bayar",
  "Webhook HMAC terverifikasi + verifikasi ulang status ke provider",
  "Refund ke sumber dana dan rekonsiliasi saldo merchant",
  "Panel merchant: API key, riwayat transaksi, penarikan",
  "Pemisahan fee gateway dan biaya platform"],
 "Memproses pembayaran QRIS clidi.net dan DuitUsaha. Refund provider teruji pada transaksi nyata; kontrak API (webhook, refund, HMAC) tuntas dan dipakai production sejak Desember 2026.",
 ["/uploads/galeri-clipkupay.jpg"]),
"cloneku": (
 "Android — solo", "Live",
 "Pengguna ingin menjalankan beberapa akun aplikasi yang sama (mis. dua WhatsApp) dalam satu perangkat tanpa root, tetapi aplikasi cloner yang ada berbahasa asing dan tidak terawat untuk Android versi baru.",
 "CloneKu me-rebrand engine virtualisasi BlackBox (fork MaxCloner) secara penuh: nama, ikon, dan identitas paket baru, antarmuka Bahasa Indonesia bertema navy. Pengguna dapat menggandakan aplikasi untuk memakai beberapa akun sekaligus tanpa root, dengan backup/restore clone dan perbaikan kompatibilitas Android 14 hasil pengujian di perangkat nyata.",
 ["Gandakan aplikasi untuk multi-akun tanpa root",
  "Antarmuka Bahasa Indonesia bertema navy",
  "Backup & restore clone",
  "Pemeriksaan update otomatis dari GitHub",
  "Kompatibilitas Android 14 teruji di perangkat nyata"],
 "Dirilis publik sebagai APK (v1.0.1, 5 Desember 2026) di GitHub Aldi1963/CloneKu dengan pemeriksaan update otomatis.",
 []),
"clipku-plus": (
 "Android & web — solo", "Live",
 "Drama pendek (dracin) sering berganti orientasi portrait/landscape di tengah judul saat pindah episode, membuat pengalaman menonton tidak nyaman.",
 "Player mengunci orientasi layar dari video pertama sebuah judul: pindah episode dengan swipe atau tombol berikutnya tidak pernah membalik orientasi di tengah judul, dan kunci hanya lepas saat berganti judul. Platformnya hadir sebagai aplikasi Android Kotlin + Jetpack Compose dan player web, dengan katalog episode dan riwayat tontonan.",
 ["Kunci orientasi per judul — tidak berbalik di tengah episode",
  "Aplikasi Android + player web",
  "Katalog episode dan riwayat tontonan",
  "Player dioptimalkan untuk drama vertikal & horizontal"],
 "Aplikasi Android dirilis publik (repo Aldi1963/Apk-Dracin); perilaku kunci orientasi teruji dari video pertama tiap judul.",
 []),
"temp-mail": (
 "Full-stack — solo", "Live",
 "Mencoba layanan baru sering memaksa memakai email utama, yang kemudian dibanjiri spam dan promosi. Pengguna butuh alamat sekali pakai untuk menerima kode verifikasi dengan cepat.",
 "Layanan email sementara di m.clipku.com/tempmail: pengguna membuat alamat sekali pakai — termasuk nama pilihan — dan membaca pesan masuk, termasuk kode OTP, langsung di browser tanpa pendaftaran. Panel admin mengelola domain penerima dan memantau kotak masuk.",
 ["Alamat sementara tanpa pendaftaran, nama bisa dipilih",
  "Pesan & kode OTP tampil hampir seketika di browser",
  "Panel admin domain penerima dan kotak masuk"],
 "Berjalan live di m.clipku.com/tempmail dan dipakai untuk kebutuhan verifikasi sehari-hari; kode terbuka di GitHub Aldi1963/Temp-Mail.",
 []),
"clidibot": (
 "Backend & bot — solo", "Arsip",
 "Penjual produk digital (Canva Pro, YouTube Premium, dan sejenisnya) butuh etalase yang hidup di tempat pembeli sudah berada: Telegram, lengkap dengan pembayaran dan pengiriman otomatis.",
 "Bot Telegram dengan katalog multi-varian (harga dan stok per varian), checkout QRIS atau saldo wallet, dan pengiriman akun otomatis begitu pembayaran terverifikasi. Di belakangnya ada voucher, garansi klaim, referral, tombol stok habis yang informatif dengan follow-up saat stok kembali, riwayat pesanan, dan panel admin yang juga dioperasikan lewat Telegram.",
 ["Katalog multi-varian dengan stok per varian",
  "Checkout QRIS / saldo wallet, kirim otomatis sesudah lunas",
  "Voucher, garansi klaim, dan referral",
  "Follow-up otomatis saat stok kembali",
  "Panel admin di dalam Telegram"],
 "Pengalaman bot toko Clidibot menjadi fondasi bot transaksi clidi.net yang kini live sebagai kanal marketplace. Clidibot sendiri diarsipkan sesudah perannya digantikan integrasi marketplace.",
 []),
"bot-telegram-store": (
 "Full-stack — solo", "Live",
 "Banyak pembeli enggan mendaftar akun hanya untuk membeli produk digital kecil. Kanal Telegram yang sudah mereka pakai setiap hari seharusnya bisa menjadi etalase toko penuh.",
 "Bot toko Telegram tanpa daftar akun: identitas pembeli adalah ID Telegram-nya, saldo bot terpisah dengan top-up QRIS, dan katalog mengikuti pola bot store populer. Versi terbarunya terintegrasi penuh ke marketplace clidi.net — harga, stok, dan status lunas selalu dari backend marketplace; riwayat pesanan bot dan website menyatu berlabel kanal; Mini App membuka etalase clidi.net di dalam Telegram dengan autentikasi initData.",
 ["Transaksi tanpa daftar akun — identitas = ID Telegram",
  "Saldo Bot terpisah + top-up QRIS",
  "Riwayat pesanan menyatu berlabel Bot/Website/Mini App",
  "Seller mengontrol kirim manual/otomatis per produk",
  "Mini App Telegram dengan autentikasi initData"],
 "Live sebagai kanal transaksi clidi.net sejak Desember 2026: pembelian lewat bot dan Mini App terbukti ujung ke ujung, termasuk refund gagal yang masuk Saldo Bot.",
 []),
"hermes3d-live": (
 "Full-stack — solo", "Live",
 "Memantau banyak agen AI yang bekerja bersamaan lewat log teks sulit dibaca sekilas — status tugas, siapa mengerjakan apa, dan progresnya tersebar.",
 "Kantor virtual 3D: setiap agen AI punya karakter dan meja, dan tugas yang sedang dikerjakan tampil sebagai aktivitas yang bergerak mengikuti status pekerjaan nyata. Halaman pengguna melakukan polling status tiap beberapa detik sehingga karakter berpindah dan bekerja mengikuti progres tugas pembangunan fitur, review, QA, sampai deploy.",
 ["Visualisasi tim AI sebagai kantor 3D real-time",
  "Karakter bergerak mengikuti status tugas nyata",
  "Polling status tiap beberapa detik",
  "Satu tampilan untuk fitur, review, QA, dan deploy"],
 "Dipakai memantau pembangunan clidi.net dan proyek lain secara real-time — setiap pekerjaan agen tercermin sebagai tugas di kantor virtual ini.",
 []),
"panel-ppob-topup": (
 "Full-stack — solo", "Live",
 "Menjual pulsa, paket data, token listrik, dan top-up game membutuhkan katalog Digiflazz yang selalu sinkron, harga yang terkendali, dan alur beli yang familiar bagi pembeli.",
 "Sistem PPOB dan top-up game terhubung ke Digiflazz dengan panel pengelolaan produk, sinkronisasi katalog, dan riwayat harga. Alur pembelian mengikuti pola brand yang familiar: pilih jenis, pilih keluarga paket, lalu pilih produk — semuanya dapat diatur dari panel admin, termasuk top-up saldo PPOB lewat QRIS dengan aturan satu top-up pending agar saldo tidak dobel.",
 ["Sinkronisasi katalog & harga Digiflazz",
  "Alur beli bertingkat: jenis → keluarga paket → produk",
  "Panel pengelolaan produk dan riwayat harga",
  "Top-up saldo PPOB via QRIS anti-dobel"],
 "Menjadi fondasi fitur PPOB di aplikasi DuitUsaha, termasuk top-up QRIS dan pengelolaan menu dari panel admin.",
 []),
"cekid-api": (
 "Backend — solo", "Live",
 "Toko top-up game harus memastikan ID pemain tujuan benar sebelum transaksi diproses, atau diamond dan voucher terkirim ke akun yang salah.",
 "Web API ringan untuk memeriksa in-game name (IGN) dari ID pemain berbagai game — Mobile Legends, Free Fire, Riot, dan lainnya — langsung ke sumber Codashop dengan parameter terbaru tiap game. Tanpa dependensi npm sama sekali: server Node.js polos dengan endpoint per game, halaman demo, dan dokumentasi.",
 ["Cek IGN Mobile Legends, Free Fire, Riot, dan lainnya",
  "Tanpa dependensi npm — Node.js polos",
  "Endpoint per game + halaman demo & dokumentasi"],
 "Open source di GitHub Aldi1963/cekid; dipakai untuk memvalidasi ID tujuan sebelum transaksi top-up diproses.",
 []),
"surveymu": (
 "Full-stack — solo", "Pengembangan",
 "Platform survei berbahasa Indonesia yang lengkap — builder fleksibel, logic branching, analitik — umumnya berbayar dan berbahasa Inggris.",
 "Platform kuisioner SaaS seperti Google Form dan Typeform, dibangun dengan Laravel, Blade, dan Tailwind CSS — multi-user, multi-domain, berbahasa Indonesia. Survey builder mendukung drag & drop dengan 20+ tipe pertanyaan (rating, NPS, matrix, file upload), logic branching, dan pengaturan identitas responden wajib/anonim per survei. Hasil dianalisis real-time dengan grafik, skor NPS, dan analitik perangkat.",
 ["Builder drag & drop, 20+ tipe pertanyaan",
  "Logic branching dan mode responden wajib/anonim",
  "Analitik real-time: grafik, NPS, perangkat",
  "Ekspor CSV, Excel, PDF dengan filter tanggal",
  "Multi-user & multi-domain"],
 "Builder, analitik, dan ekspor selesai dibangun sebagai platform SaaS berbahasa Indonesia yang siap dipakai multi-user.",
 []),
"event-ticketing-hub": (
 "Full-stack — solo", "Pengembangan",
 "Penyelenggara acara kecil membutuhkan katalog event, pemesanan, dan manajemen tiket dalam satu aplikasi web yang cepat dibangun dan mudah di-deploy.",
 "Aplikasi ticketing dengan React, Express, dan Drizzle ORM: katalog event, halaman detail, pemesanan tiket, dan pengelolaan pesanan. Dibangun cepat di Replit lalu disiapkan untuk deploy cPanel, dengan skema database bersama antara client dan server dan komponen UI siap pakai.",
 ["Katalog event + halaman detail",
  "Pemesanan tiket dan pengelolaan pesanan",
  "Skema database bersama client–server (TypeScript)",
  "Alur checkout ringkas"],
 "Arsitektur full-stack TypeScript modern selesai dibangun dan disiapkan untuk deployment cPanel.",
 []),
"tols": (
 "Backend & bot — solo", "Live",
 "Alat bantu dan verifikasi yang tersebar di banyak bot membuat pengguna berpindah-pindah; fitur berbayar di bot juga butuh pembayaran yang rapi.",
 "Suite bot Telegram serbaguna (\"mega productivity bot\") dengan web app pendamping: berbagai alat bantu dan verifikasi dalam satu bot, antarmuka dwibahasa, dan pembayaran QRIS instan lewat webhook Clipku Pay untuk fitur berbayar. Dibangun dengan Python dan Telegram Bot API v20+, berjalan di Linux/Windows/macOS.",
 ["Banyak alat bantu & verifikasi dalam satu bot",
  "Web app pendamping, antarmuka dwibahasa",
  "Fitur berbayar via QRIS (webhook Clipku Pay)",
  "Lintas platform: Linux/Windows/macOS"],
 "Dirilis publik dengan lisensi MIT di GitHub Aldi1963/Tols; pembayaran fitur berbayar terintegrasi Clipku Pay.",
 []),
"sonzai-x-api": (
 "Backend — solo", "Pengembangan",
 "API yang berjalan di Cloudflare Worker terikat batas runtime serverless; untuk kendali penuh atas proses dan biaya, layanan perlu dipindah ke VPS sendiri.",
 "Migrasi API dari Cloudflare Worker (JavaScript) ke Python/Flask untuk deployment di VPS: struktur modular dengan routes terpisah, background worker, penyimpanan state JSON, dan frontend API explorer statis untuk mencoba endpoint dari browser. Runtime-nya kini proses gunicorn biasa yang mudah diawasi.",
 ["Migrasi Worker (JS) → Flask (Python)",
  "Routes modular + background worker",
  "API explorer untuk mencoba endpoint",
  "Proses gunicorn mudah diawasi di VPS"],
 "Migrasi selesai: layanan berjalan sebagai proses gunicorn di VPS dengan kendali penuh atas runtime dan biaya.",
 []),
"layanan-proxy-pribadi": (
 "Infrastruktur — solo", "Live",
 "Pengujian layanan dari berbagai titik jaringan dan akses aman ke server-server Clipku membutuhkan jalur proxy yang terkendali dan terpantau.",
 "Layanan proxy di VPS pribadi: konfigurasi proxy HTTP/SOCKS dengan autentikasi, pemantauan uptime, dan rotasi alamat keluar. Infrastruktur ini mendukung pengujian layanan dari berbagai titik jaringan dan akses aman ke server-server Clipku, dioperasikan dengan pengawasan tunnel dan pemulihan otomatis.",
 ["Proxy HTTP/SOCKS terautentikasi",
  "Pemantauan uptime & rotasi alamat keluar",
  "Pengawasan tunnel dengan pemulihan otomatis"],
 "Beroperasi sebagai infrastruktur internal yang mendukung pengujian jaringan dan akses aman ke server Clipku setiap hari.",
 []),
"portofolio-rust": (
 "Full-stack — solo", "Live",
 "Website portofolio berbasis PHP + MySQL terasa berat untuk situs pribadi: banyak komponen yang harus dirawat, dipindah, dan dicadangkan hanya untuk menampilkan karya.",
 "Portofolio ini ditulis ulang dalam Rust menjadi satu binary ringan dengan database SQLite satu file — tanpa PHP, MySQL, atau framework berat. CSS dan JavaScript tertanam di binary, database dibuat dan di-seed otomatis saat pertama jalan, dan panel admin menyediakan CRUD proyek, blog, layanan, testimoni, skill, pengalaman, FAQ, inbox pesan, dan moderasi komentar. Keamanan admin memakai hash Argon2, cookie sesi HttpOnly, CSRF, dan kunci akun setelah lima kali gagal login.",
 ["Satu binary Rust + SQLite satu file",
  "Panel admin lengkap: proyek, blog, layanan, skill, FAQ, inbox",
  "Mode terang/gelap dan logo teknologi inline",
  "Keamanan: Argon2, CSRF, lockout login",
  "Sertifikat Let's Encrypt memperpanjang otomatis"],
 "Live di aldi.clidi.net sebagai service systemd di belakang nginx dan Cloudflare — situs yang sedang Anda baca, termasuk halaman studi kasus ini.",
 ["/uploads/galeri-portofolio-beranda.jpg", "/uploads/galeri-portofolio-daftar.jpg",
  "/uploads/galeri-portofolio-admin.jpg"]),
}

def main():
    c = sqlite3.connect(DB)
    n = 0
    for slug, (role, status, problem, solution, feats, results, gal) in D.items():
        cur = c.execute(
            """UPDATE projects SET role=?, status=?, problem=?, solution=?,
               features=?, results=?, gallery=? WHERE slug=?""",
            (role, status, problem, solution, "\n".join(feats), results, "\n".join(gal), slug))
        n += cur.rowcount
        if cur.rowcount == 0:
            print("TIDAK ADA:", slug)
    # portofolio-rust demo_url lama -> domain baru
    c.execute("UPDATE projects SET demo_url='https://aldi.clidi.net' WHERE slug='portofolio-rust'")
    c.commit()
    print("terupdate:", n, "proyek")

if __name__ == "__main__":
    main()
