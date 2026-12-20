#!/usr/bin/env python3
"""Isi highlights + technologies + penebalan kata kunci deskripsi experience.
Semua poin diturunkan dari deskripsi existing (faktual, tanpa karangan)."""
import sqlite3, sys

DB = sys.argv[1] if len(sys.argv) > 1 else "/var/lib/portofolio/portfolio.db"

# id -> (description dgn **bold**, highlights[], technologies)
D = {
6: ("Marketplace produk digital multi-seller: evolusi **PHP → Rust → Go Fiber + MySQL + Next.js**. Stok terenkripsi anti-oversell, ledger double-entry, pembayaran **QRIS terverifikasi server**, bot Telegram + Mini App, backup offsite dan restore drill mingguan. **Go-live publik Desember 2026**.",
    ["Stok terenkripsi **AES-256-GCM** anti-oversell dengan row locking **SKIP LOCKED**",
     "**Ledger double-entry** + pembayaran QRIS terverifikasi server",
     "**Bot Telegram + Mini App** untuk transaksi tanpa daftar akun",
     "Backup offsite harian + restore drill mingguan"],
    "Go Fiber,MySQL,Next.js,TypeScript,Redis"),
7: ("Aplikasi Android dan Windows untuk **kasir/POS**, pembukuan, stok, utang-piutang, dan **PPOB Digiflazz**. **Offline-first** dengan kunci idempotensi, OTP WhatsApp, dan pengingat utang otomatis.",
    ["Kasir/POS, pembukuan, stok, dan utang-piutang dalam satu aplikasi",
     "**PPOB & top-up game** terintegrasi Digiflazz",
     "**Offline-first**: sinkronisasi aman anti-dobel dengan kunci idempotensi",
     "OTP WhatsApp + pengingat utang otomatis"],
    "Kotlin,Jetpack Compose,Node.js,PostgreSQL"),
8: ("Gateway WhatsApp self-hosted (**Go + PostgreSQL**, repo publik **wblash**) untuk OTP dan notifikasi, serta payment gateway **QRIS** dengan webhook HMAC, refund, dan rekonsiliasi merchant.",
    ["Gateway WhatsApp self-hosted — repo publik **wblash** (MIT)",
     "Payment gateway QRIS: **webhook HMAC**, refund, rekonsiliasi merchant",
     "Kanal OTP & notifikasi untuk DuitUsaha dan marketplace"],
    "Go,PostgreSQL,PHP,MySQL"),
9: ("**Clidibot** (bot jualan produk digital), SaaS bot toko Telegram, dan fondasi **toko-digital v2/v3** yang kemudian menjadi marketplace clidi.net. Temp Mail dan CLIPKU+ juga lahir pada periode ini.",
    ["**Clidibot**: bot jualan produk digital dengan QRIS otomatis",
     "Fondasi **toko-digital v2/v3** → marketplace clidi.net",
     "Temp Mail dan CLIPKU+ lahir pada periode ini"],
    "Python,Telegram Bot API,Laravel"),
10: ("**SurveyMu** (SaaS survei), Event Ticketing Hub, **CekID API**, Sonzai X API, Tols, serta VibeBuilder dan NEXORA AI yang kemudian dipensiunkan. Periode eksplorasi yang membentuk pola arsitektur produk-produk berikutnya.",
    ["**SurveyMu**, Event Ticketing Hub, **CekID API**, Sonzai X API, Tols",
     "VibeBuilder & NEXORA AI dibangun lalu dipensiunkan",
     "Periode eksplorasi yang membentuk arsitektur produk berikutnya"],
    "Laravel,React,TypeScript,Python"),
}

c = sqlite3.connect(DB)
n = 0
for eid, (desc, points, tech) in D.items():
    cur = c.execute("UPDATE experience SET description=?, highlights=?, technologies=? WHERE id=?",
                    (desc, "\n".join(points), tech, eid))
    n += cur.rowcount
c.commit()
print("terupdate:", n, "entri")
