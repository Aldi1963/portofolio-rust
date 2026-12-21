use rusqlite::types::Value;
use rusqlite::{params, Connection};
use std::collections::HashMap;

use crate::auth::Session;
use crate::db::{count, query_one, query_rows, v_i64, v_str, Row};
use crate::icons::icon;
use crate::util::{esc, excerpt, format_date_id, slugify};
use crate::views::Settings;

pub fn admin_layout(s: &Settings, session: &Session, title: &str, active: &str, body: &str) -> String {
    let site = crate::db::setting(s, "site_name", "Aldi Portfolio");
    let unread = 0; // diisi caller lewat body bila perlu; badge sederhana di dashboard
    let _ = unread;
    let item = |key: &str, href: &str, icon_name: &str, label: &str| {
        format!(
            "<a href=\"{}\"{}>{} {}</a>",
            href,
            if active == key { " class=\"active\"" } else { "" },
            icon(icon_name, 18),
            label
        )
    };
    format!(
        r#"<!DOCTYPE html>
<html lang="id">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title} — Admin {site}</title>
<link rel="icon" href="/favicon.svg" type="image/svg+xml">
<link rel="preconnect" href="https://fonts.googleapis.com">
<link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
<link href="https://fonts.googleapis.com/css2?family=Inter:wght@300;400;500;600;700;800;900&family=JetBrains+Mono:wght@400;500;600&display=swap" rel="stylesheet">
<link rel="stylesheet" href="/assets/style.css?v={cssv}">
<script>try{{document.documentElement.dataset.theme=localStorage.getItem('theme')||'dark';}}catch(e){{document.documentElement.dataset.theme='dark';}}</script>
</head>
<body class="admin-body">
<div class="admin-topbar">
<button onclick="toggleSide()" aria-label="Menu">{burger}</button>
<span class="brand">{site}<span>.</span></span>
<button type="button" class="theme-btn" onclick="toggleTheme()" aria-label="Ganti tema"><span class="ic-moon">{moon}</span><span class="ic-sun">{sun}</span></button>
</div>
<div class="overlay" id="overlay" onclick="toggleSide()"></div>
<aside class="admin-side" id="sidebar">
<div class="brand">{site}<span>.</span></div>
<nav>{items}</nav>
<div class="side-foot">
<button type="button" class="theme-btn" onclick="toggleTheme()"><span class="ic-moon">{moon}</span><span class="ic-sun">{sun}</span><span>Ganti Tema</span></button>
<a href="/" target="_blank">{globe} Lihat Website</a>
<form method="post" action="/admin/logout">
<input type="hidden" name="csrf" value="{csrf}">
<button class="link-btn logout-btn" type="submit">{logout} Logout ({user})</button>
</form>
</div>
</aside>
<main class="admin-main">{body}</main>
<script>
function toggleSide(){{
  document.getElementById('sidebar').classList.toggle('open');
  document.getElementById('overlay').classList.toggle('show');
}}
function toggleTheme(){{var h=document.documentElement;var t=h.dataset.theme==='dark'?'light':'dark';h.dataset.theme=t;try{{localStorage.setItem('theme',t)}}catch(e){{}}}}
function closeRowMenus(except){{
  document.querySelectorAll('.row-menu-list').forEach(function(m){{
    if (m !== except) {{ m.hidden = true; }}
  }});
  document.querySelectorAll('.kebab-btn').forEach(function(b){{
    if (!except || b._menu !== except) {{
      b.setAttribute('aria-expanded', 'false');
    }}
  }});
}}
function placeRowMenu(btn, menu){{
  // Menu dipindah ke body agar tidak tertimpa sel sticky kolom Aksi
  // (konteks tumpukan sel sticky membuat z-index menu bersifat lokal).
  if (menu.parentElement !== document.body) {{ document.body.appendChild(menu); }}
  var r = btn.getBoundingClientRect();
  menu.style.visibility = 'hidden';
  menu.hidden = false;
  var mw = menu.offsetWidth, mh = menu.offsetHeight;
  var left = Math.max(8, Math.min(r.right - mw, window.innerWidth - mw - 8));
  var top = r.bottom + 6;
  if (top + mh > window.innerHeight - 8) {{ top = Math.max(8, r.top - mh - 6); }}
  menu.style.left = left + 'px';
  menu.style.top = top + 'px';
  menu.style.visibility = '';
}}
document.addEventListener('click', function(ev){{
  var btn = ev.target.closest('.kebab-btn');
  if (btn) {{
    if (!btn._menu) {{ btn._menu = btn.parentElement.querySelector('.row-menu-list'); }}
    var menu = btn._menu;
    var wasHidden = menu.hidden;
    closeRowMenus(null);
    if (wasHidden) {{
      placeRowMenu(btn, menu);
      btn.setAttribute('aria-expanded', 'true');
    }}
    ev.stopPropagation();
    return;
  }}
  if (!ev.target.closest('.row-menu-list')) {{ closeRowMenus(null); }}
}});
document.addEventListener('keydown', function(ev){{
  if (ev.key === 'Escape') {{ closeRowMenus(null); }}
}});
window.addEventListener('resize', function(){{ closeRowMenus(null); }});
document.addEventListener('scroll', function(ev){{
  if (!ev.target.closest || !ev.target.closest('.row-menu-list')) {{ closeRowMenus(null); }}
}}, true);
</script>
</body>
</html>"#,
        title = esc(title),
        cssv = crate::style::css_version(),
        site = esc(site),
        items = [
            item("dashboard", "/admin", "layout-dashboard", "Dashboard"),
            item("projects", "/admin/projects", "folder-git-2", "Proyek"),
            item("blogs", "/admin/blogs", "pen-line", "Blog"),
            item("categories", "/admin/categories", "tag", "Kategori"),
            item("services", "/admin/services", "layers", "Layanan"),
            item("testimonials", "/admin/testimonials", "star", "Testimoni"),
            item("skills", "/admin/skills", "wrench", "Skill"),
            item("experience", "/admin/experience", "route", "Pengalaman"),
            item("faqs", "/admin/faqs", "circle-help", "FAQ"),
            item("messages", "/admin/messages", "inbox", "Pesan Masuk"),
            item("comments", "/admin/comments", "messages-square", "Komentar"),
            item("settings", "/admin/settings", "settings", "Pengaturan"),
            item("password", "/admin/change-password", "key-round", "Ganti Password"),
        ]
        .join(""),
        csrf = esc(&session.csrf),
        user = esc(&session.username),
        globe = icon("globe", 18),
        logout = icon("log-out", 16),
        burger = icon("menu", 24),
        moon = icon("moon", 18),
        sun = icon("sun", 18),
        body = body,
    )
}

// ---------------- aksi baris (pola clidi.net) ----------------
// >=2 aksi: satu tombol titik tiga membuka dropdown. 1 aksi: tombol langsung.
// 0 aksi: "—". Rute, CSRF, dan konfirmasi sama seperti sebelumnya;
// yang berubah hanya cara menampilkannya.

pub struct RowAction {
    pub label: &'static str,
    pub icon: &'static str,
    pub href: Option<String>,
    pub post: Option<(String, Option<&'static str>)>, // (action, confirm)
    pub danger: bool,
}

fn render_action_item(csrf: &str, a: &RowAction, in_menu: bool) -> String {
    let cls = if in_menu {
        if a.danger { "menu-item danger" } else { "menu-item" }
    } else if a.danger {
        "btn small danger-btn"
    } else {
        "btn small ghost"
    };
    let inner = format!("{}<span>{}</span>", icon(a.icon, 16), a.label);
    if let Some(href) = &a.href {
        format!("<a class=\"{}\" href=\"{}\">{}</a>", cls, esc(href), inner)
    } else if let Some((action, confirm)) = &a.post {
        let onsubmit = match confirm {
            Some(msg) => format!(" onsubmit=\"return confirm('{}')\"", msg),
            None => String::new(),
        };
        format!(
            "<form method=\"post\" action=\"{}\"{}><input type=\"hidden\" name=\"csrf\" value=\"{}\"><button class=\"{}\" type=\"submit\">{}</button></form>",
            esc(action),
            onsubmit,
            esc(csrf),
            cls,
            inner
        )
    } else {
        String::new()
    }
}

pub fn row_actions(csrf: &str, items: Vec<RowAction>) -> String {
    match items.len() {
        0 => "<span class=\"no-actions\">—</span>".to_string(),
        1 => format!(
            "<div class=\"row-actions\">{}</div>",
            render_action_item(csrf, &items[0], false)
        ),
        _ => {
            let list = items
                .iter()
                .map(|a| render_action_item(csrf, a, true))
                .collect::<Vec<_>>()
                .join("");
            format!(
                "<div class=\"row-actions\"><div class=\"row-menu\"><button type=\"button\" class=\"kebab-btn\" aria-haspopup=\"menu\" aria-expanded=\"false\" aria-label=\"Aksi\">{}</button><div class=\"row-menu-list\" role=\"menu\" hidden>{}</div></div></div>",
                icon("ellipsis-vertical", 18),
                list
            )
        }
    }
}

pub fn login_page(s: &Settings, error: &str) -> String {
    let site = crate::db::setting(s, "site_name", "Aldi Portfolio");
    let err = if error.is_empty() {
        String::new()
    } else {
        format!("<div class=\"alert err\">{}</div>", esc(error))
    };
    format!(
        r#"<!DOCTYPE html>
<html lang="id">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Login Admin — {site}</title>
<link rel="icon" href="/favicon.svg" type="image/svg+xml">
<link rel="preconnect" href="https://fonts.googleapis.com">
<link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
<link href="https://fonts.googleapis.com/css2?family=Inter:wght@300;400;500;600;700;800;900&family=JetBrains+Mono:wght@400;500;600&display=swap" rel="stylesheet">
<link rel="stylesheet" href="/assets/style.css?v={cssv}">
<script>try{{document.documentElement.dataset.theme=localStorage.getItem('theme')||'dark';}}catch(e){{document.documentElement.dataset.theme='dark';}}</script>
</head>
<body class="admin-body">
<div class="login-wrap"><div class="login-card">
<div class="brand">{site}<span>.</span></div>
<p>Login Admin</p>
{err}
<form method="post" action="/admin/login">
<div class="field"><label>Username</label><input type="text" name="username" required autofocus autocomplete="username"></div>
<div class="field"><label>Password</label><input type="password" name="password" required autocomplete="current-password"></div>
<button class="btn" type="submit">Login</button>
</form>
<p style="margin-top:18px;margin-bottom:0"><a href="/" class="login-back">← Kembali ke website</a></p>
</div></div>
</body>
</html>"#,
        cssv = crate::style::css_version(),
        site = esc(site),
        err = err
    )
}

pub fn dashboard(conn: &Connection, s: &Settings, session: &Session) -> String {
    let stat = |icon_name: &str, n: i64, label: &str, href: &str| {
        format!(
            "<a href=\"{}\" style=\"text-decoration:none\"><div class=\"stat\"><b>{} {}</b><span>{}</span></div></a>",
            href,
            icon(icon_name, 26),
            n,
            label
        )
    };
    let unread = count(conn, "SELECT COUNT(*) FROM contacts WHERE is_read = 0", &[]);
    let pending_comments = count(conn, "SELECT COUNT(*) FROM comments WHERE is_approved = 0", &[]);
    let visitors_today = count(
        conn,
        "SELECT COUNT(*) FROM visitors WHERE date(visited_at) = date('now')",
        &[],
    );
    let visitors_total = count(conn, "SELECT COUNT(*) FROM visitors", &[]);
    let recent = query_rows(
        conn,
        "SELECT * FROM contacts ORDER BY created_at DESC LIMIT 5",
        &[],
    );
    let recent_html = if recent.is_empty() {
        "<p style=\"color:var(--muted)\">Belum ada pesan masuk.</p>".to_string()
    } else {
        let rows = recent
            .iter()
            .map(|r| {
                format!(
                    "<tr><td>{}{}</td><td>{}</td><td>{}</td><td><a href=\"/admin/messages/{}\">Buka</a></td></tr>",
                    if v_i64(r, "is_read") == 0 { "<span class=\"unread-dot\"></span>" } else { "" },
                    esc(&v_str(r, "name")),
                    esc(&excerpt(&v_str(r, "subject"), 40)),
                    esc(&format_date_id(&v_str(r, "created_at"))),
                    v_i64(r, "id")
                )
            })
            .collect::<Vec<_>>()
            .join("");
        format!(
            "<table class=\"list\"><tr><th>Nama</th><th>Subjek</th><th>Tanggal</th><th></th></tr>{}</table>",
            rows
        )
    };
    let body = format!(
        r#"<h1>Dashboard</h1>
<p class="sub">Halo, {user}! Ringkasan website portofolio Anda.</p>
<div class="admin-stats">
{stats}
</div>
<div class="admin-stats">
{stats2}
</div>
<h2 style="margin:10px 0 16px">Pesan Terbaru</h2>
{recent}"#,
        user = esc(&session.username),
        stats = [
            stat("folder-git-2", count(conn, "SELECT COUNT(*) FROM projects", &[]), "Proyek", "/admin/projects"),
            stat("pen-line", count(conn, "SELECT COUNT(*) FROM blogs WHERE status='published'", &[]), "Blog Terbit", "/admin/blogs"),
            stat("inbox", unread, "Pesan Belum Dibaca", "/admin/messages"),
            stat("messages-square", pending_comments, "Komentar Menunggu", "/admin/comments"),
        ]
        .join(""),
        stats2 = [
            stat("eye", visitors_today, "Pengunjung Hari Ini", "/admin"),
            stat("globe", visitors_total, "Total Pengunjung", "/admin"),
            stat("star", count(conn, "SELECT COUNT(*) FROM testimonials", &[]), "Testimoni", "/admin/testimonials"),
            stat("mail", count(conn, "SELECT COUNT(*) FROM newsletter WHERE is_active=1", &[]), "Subscriber Newsletter", "/admin"),
        ]
        .join(""),
        recent = recent_html,
    );
    admin_layout(s, session, "Dashboard", "dashboard", &body)
}

// ---------------- CRUD generik ----------------

#[derive(Clone, Copy)]
pub enum Kind {
    Text,
    TextArea,
    Number,
    Price,
    Checkbox,
    Date,
    SelectCats(&'static str),
    Select(&'static [&'static str]),
}

pub struct Field {
    pub name: &'static str,
    pub label: &'static str,
    pub kind: Kind,
    pub full: bool,
}

const fn f(name: &'static str, label: &'static str, kind: Kind) -> Field {
    Field { name, label, kind, full: false }
}
const fn ff(name: &'static str, label: &'static str, kind: Kind) -> Field {
    Field { name, label, kind, full: true }
}

pub struct Entity {
    pub key: &'static str,
    pub table: &'static str,
    pub title: &'static str,
    pub list_cols: Vec<(&'static str, &'static str)>,
    pub fields: Vec<Field>,
    pub order: &'static str,
    pub slug_from: Option<&'static str>,
}

pub fn entities() -> Vec<Entity> {
    vec![
        Entity {
            key: "projects",
            table: "projects",
            title: "Proyek",
            list_cols: vec![("title", "Judul"), ("category_name", "Kategori"), ("views", "Views"), ("is_active", "Aktif")],
            fields: vec![
                ff("title", "Judul *", Kind::Text),
                f("slug", "Slug (kosongkan = otomatis)", Kind::Text),
                f("category_id", "Kategori", Kind::SelectCats("project")),
                ff("short_description", "Deskripsi Singkat", Kind::TextArea),
                ff("description", "Deskripsi Lengkap (HTML/Markdown)", Kind::TextArea),
                f("thumbnail", "URL Thumbnail", Kind::Text),
                f("technologies", "Teknologi (pisah koma)", Kind::Text),
                f("demo_url", "URL Demo", Kind::Text),
                f("github_url", "URL GitHub", Kind::Text),
                f("client_name", "Nama Klien", Kind::Text),
                f("project_date", "Tanggal Proyek", Kind::Date),
                f("role", "Peran (mis. Full-stack — solo)", Kind::Text),
                f("status", "Status Proyek", Kind::Select(&["", "Live", "Pengembangan", "Arsip"])),
                ff("problem", "Masalah (studi kasus)", Kind::TextArea),
                ff("solution", "Solusi (studi kasus)", Kind::TextArea),
                ff("features", "Fitur Utama (satu baris per fitur)", Kind::TextArea),
                ff("results", "Hasil (fakta terverifikasi)", Kind::TextArea),
                ff("gallery", "Galeri Screenshot (satu URL per baris, maks 4)", Kind::TextArea),
                f("sort_order", "Urutan", Kind::Number),
                f("is_featured", "Proyek Pilihan", Kind::Checkbox),
                f("is_active", "Aktif", Kind::Checkbox),
            ],
            order: "sort_order, id DESC",
            slug_from: Some("title"),
        },
        Entity {
            key: "blogs",
            table: "blogs",
            title: "Blog",
            list_cols: vec![("title", "Judul"), ("status", "Status"), ("views", "Views"), ("published_at", "Terbit")],
            fields: vec![
                ff("title", "Judul *", Kind::Text),
                f("slug", "Slug (kosongkan = otomatis)", Kind::Text),
                f("category_id", "Kategori", Kind::SelectCats("blog")),
                f("status", "Status", Kind::Select(&["draft", "published", "archived"])),
                ff("excerpt", "Ringkasan", Kind::TextArea),
                ff("content", "Konten (HTML/Markdown)", Kind::TextArea),
                f("thumbnail", "URL Thumbnail", Kind::Text),
                f("tags", "Tags (pisah koma)", Kind::Text),
                f("is_featured", "Tulisan Pilihan", Kind::Checkbox),
            ],
            order: "created_at DESC",
            slug_from: Some("title"),
        },
        Entity {
            key: "categories",
            table: "categories",
            title: "Kategori",
            list_cols: vec![("name", "Nama"), ("type", "Tipe"), ("slug", "Slug"), ("is_active", "Aktif")],
            fields: vec![
                f("name", "Nama *", Kind::Text),
                f("slug", "Slug (kosongkan = otomatis)", Kind::Text),
                f("type", "Tipe", Kind::Select(&["project", "blog"])),
                f("color", "Warna (hex)", Kind::Text),
                ff("description", "Deskripsi", Kind::TextArea),
                f("sort_order", "Urutan", Kind::Number),
                f("is_active", "Aktif", Kind::Checkbox),
            ],
            order: "type, sort_order, id",
            slug_from: Some("name"),
        },
        Entity {
            key: "services",
            table: "services",
            title: "Layanan",
            list_cols: vec![("title", "Judul"), ("price", "Harga"), ("is_active", "Aktif")],
            fields: vec![
                f("title", "Judul *", Kind::Text),
                f("slug", "Slug (kosongkan = otomatis)", Kind::Text),
                f("icon", "Ikon (nama Lucide: code, layers, palette, wrench, …)", Kind::Text),
                f("price", "Harga (Rp)", Kind::Price),
                f("price_unit", "Satuan (project/month)", Kind::Text),
                f("sort_order", "Urutan", Kind::Number),
                ff("description", "Deskripsi", Kind::TextArea),
                ff("features", "Fitur (pisah koma)", Kind::TextArea),
                f("is_active", "Aktif", Kind::Checkbox),
            ],
            order: "sort_order, id",
            slug_from: Some("title"),
        },
        Entity {
            key: "testimonials",
            table: "testimonials",
            title: "Testimoni",
            list_cols: vec![("client_name", "Klien"), ("client_company", "Perusahaan"), ("rating", "Rating"), ("is_active", "Aktif")],
            fields: vec![
                f("client_name", "Nama Klien *", Kind::Text),
                f("client_position", "Jabatan", Kind::Text),
                f("client_company", "Perusahaan", Kind::Text),
                f("rating", "Rating (1-5)", Kind::Number),
                ff("content", "Isi Testimoni *", Kind::TextArea),
                f("sort_order", "Urutan", Kind::Number),
                f("is_active", "Aktif", Kind::Checkbox),
            ],
            order: "sort_order, id",
            slug_from: None,
        },
        Entity {
            key: "skills",
            table: "skills",
            title: "Skill",
            list_cols: vec![("name", "Nama"), ("category", "Kategori"), ("percentage", "%"), ("is_active", "Aktif")],
            fields: vec![
                f("name", "Nama *", Kind::Text),
                f("percentage", "Persentase (0-100)", Kind::Number),
                f("category", "Kategori", Kind::Select(&["frontend", "backend", "design", "tools", "technical"])),
                f("color", "Warna (hex)", Kind::Text),
                f("sort_order", "Urutan", Kind::Number),
                f("is_active", "Aktif", Kind::Checkbox),
            ],
            order: "sort_order, id",
            slug_from: None,
        },
        Entity {
            key: "experience",
            table: "experience",
            title: "Pengalaman",
            list_cols: vec![("title", "Judul"), ("company", "Perusahaan"), ("type", "Tipe"), ("start_date", "Mulai")],
            fields: vec![
                f("title", "Judul *", Kind::Text),
                f("company", "Perusahaan/Institusi", Kind::Text),
                f("location", "Lokasi", Kind::Text),
                f("type", "Tipe", Kind::Select(&["work", "education", "certification"])),
                f("start_date", "Tanggal Mulai", Kind::Date),
                f("end_date", "Tanggal Selesai", Kind::Date),
                ff("description", "Deskripsi (tebalkan kata kunci dengan **teks**)", Kind::TextArea),
                ff("highlights", "Poin Pencapaian (satu baris per poin)", Kind::TextArea),
                f("technologies", "Teknologi (pisah koma)", Kind::Text),
                f("sort_order", "Urutan", Kind::Number),
                f("is_current", "Masih Berlangsung", Kind::Checkbox),
            ],
            order: "sort_order, start_date DESC",
            slug_from: None,
        },
        Entity {
            key: "faqs",
            table: "faqs",
            title: "FAQ",
            list_cols: vec![("question", "Pertanyaan"), ("sort_order", "Urutan"), ("is_active", "Aktif")],
            fields: vec![
                ff("question", "Pertanyaan *", Kind::Text),
                ff("answer", "Jawaban *", Kind::TextArea),
                f("sort_order", "Urutan", Kind::Number),
                f("is_active", "Aktif", Kind::Checkbox),
            ],
            order: "sort_order, id",
            slug_from: None,
        },
    ]
}

pub fn find_entity(key: &str) -> Option<Entity> {
    entities().into_iter().find(|e| e.key == key)
}

fn cell_text(row: &Row, col: &str) -> String {
    match col {
        "is_active" | "is_featured" | "is_current" => {
            if v_i64(row, col) == 1 {
                "<span class=\"pill green\">Ya</span>".to_string()
            } else {
                "<span class=\"pill gray\">Tidak</span>".to_string()
            }
        }
        "price" => crate::util::rupiah(crate::db::v_f64(row, col)),
        "published_at" | "start_date" | "created_at" => esc(&format_date_id(&v_str(row, col))),
        "status" => format!("<span class=\"pill\">{}</span>", esc(&v_str(row, col))),
        _ => esc(&excerpt(&v_str(row, col), 60)),
    }
}

pub fn entity_list(conn: &Connection, s: &Settings, session: &Session, e: &Entity, flash: &str) -> String {
    let sql = if e.table == "projects" {
        format!(
            "SELECT p.*, c.name AS category_name FROM projects p LEFT JOIN categories c ON c.id = p.category_id ORDER BY p.{}",
            e.order
        )
    } else {
        format!("SELECT * FROM {} ORDER BY {}", e.table, e.order)
    };
    let rows = query_rows(conn, &sql, &[]);
    let head = e
        .list_cols
        .iter()
        .map(|(_, label)| format!("<th>{}</th>", label))
        .collect::<Vec<_>>()
        .join("");
    let body_rows = rows
        .iter()
        .map(|r| {
            let cells = e
                .list_cols
                .iter()
                .map(|(col, _)| format!("<td>{}</td>", cell_text(r, col)))
                .collect::<Vec<_>>()
                .join("");
            let id = v_i64(r, "id");
            format!(
                "<tr>{}<td>{}</td></tr>",
                cells,
                row_actions(
                    &session.csrf,
                    vec![
                        RowAction {
                            label: "Edit",
                            icon: "pen-line",
                            href: Some(format!("/admin/{}/{}/edit", e.key, id)),
                            post: None,
                            danger: false,
                        },
                        RowAction {
                            label: "Hapus",
                            icon: "trash-2",
                            href: None,
                            post: Some((
                                format!("/admin/{}/{}/delete", e.key, id),
                                Some("Hapus data ini?"),
                            )),
                            danger: true,
                        },
                    ],
                )
            )
        })
        .collect::<Vec<_>>()
        .join("");
    let flash_html = if flash.is_empty() {
        String::new()
    } else {
        format!("<div class=\"alert ok\">{}</div>", esc(flash))
    };
    let body = format!(
        r#"<h1>{title}</h1>
<p class="sub">{count} data. <a class="btn small" href="/admin/{key}/new">+ Tambah {title}</a></p>
{flash}
<table class="list"><tr>{head}<th>Aksi</th></tr>{rows}</table>"#,
        title = e.title,
        count = rows.len(),
        key = e.key,
        flash = flash_html,
        head = head,
        rows = if body_rows.is_empty() {
            format!("<tr><td colspan=\"{}\">Belum ada data.</td></tr>", e.list_cols.len() + 1)
        } else {
            body_rows
        },
    );
    admin_layout(s, session, e.title, e.key, &body)
}

pub fn entity_form(
    conn: &Connection,
    s: &Settings,
    session: &Session,
    e: &Entity,
    id: Option<i64>,
    error: &str,
) -> String {
    let row = id.and_then(|i| {
        query_one(
            conn,
            &format!("SELECT * FROM {} WHERE id = ?1", e.table),
            &[&i],
        )
    });
    let val = |name: &str| -> String {
        row.as_ref().map(|r| v_str(r, name)).unwrap_or_default()
    };
    let fields_html = e
        .fields
        .iter()
        .map(|field| {
            let v = val(field.name);
            let input = match field.kind {
                Kind::Text => format!(
                    "<input type=\"text\" name=\"{}\" value=\"{}\">",
                    field.name,
                    esc(&v)
                ),
                Kind::TextArea => format!(
                    "<textarea name=\"{}\"{}>{}</textarea>",
                    field.name,
                    if field.name == "content" || field.name == "description" {
                        " style=\"min-height:220px\""
                    } else {
                        ""
                    },
                    esc(&v)
                ),
                Kind::Number | Kind::Price => format!(
                    "<input type=\"number\" step=\"any\" name=\"{}\" value=\"{}\">",
                    field.name,
                    esc(&v)
                ),
                Kind::Date => format!(
                    "<input type=\"date\" name=\"{}\" value=\"{}\">",
                    field.name,
                    esc(&v.chars().take(10).collect::<String>())
                ),
                Kind::Checkbox => {
                    let checked = if row.is_none() {
                        field.name == "is_active"
                    } else {
                        v == "1"
                    };
                    format!(
                        "<label class=\"check\"><input type=\"checkbox\" name=\"{}\" value=\"1\"{}> {}</label>",
                        field.name,
                        if checked { " checked" } else { "" },
                        field.label
                    )
                }
                Kind::SelectCats(cat_type) => {
                    let cats = query_rows(
                        conn,
                        "SELECT id, name FROM categories WHERE type = ?1 ORDER BY sort_order, id",
                        &[&cat_type],
                    );
                    let mut opts = "<option value=\"\">— Tanpa kategori —</option>".to_string();
                    for c in cats {
                        let cid = v_i64(&c, "id").to_string();
                        opts.push_str(&format!(
                            "<option value=\"{}\"{}>{}</option>",
                            cid,
                            if cid == v { " selected" } else { "" },
                            esc(&v_str(&c, "name"))
                        ));
                    }
                    format!("<select name=\"{}\">{}</select>", field.name, opts)
                }
                Kind::Select(options) => {
                    let opts = options
                        .iter()
                        .map(|o| {
                            format!(
                                "<option value=\"{}\"{}>{}</option>",
                                o,
                                if *o == v { " selected" } else { "" },
                                o
                            )
                        })
                        .collect::<Vec<_>>()
                        .join("");
                    format!("<select name=\"{}\">{}</select>", field.name, opts)
                }
            };
            if matches!(field.kind, Kind::Checkbox) {
                format!(
                    "<div class=\"field{}\" style=\"align-self:center\">{}</div>",
                    if field.full { " full" } else { "" },
                    input
                )
            } else {
                format!(
                    "<div class=\"field{}\"><label>{}</label>{}</div>",
                    if field.full { " full" } else { "" },
                    field.label,
                    input
                )
            }
        })
        .collect::<Vec<_>>()
        .join("");
    let action = match id {
        Some(i) => format!("/admin/{}/{}/edit", e.key, i),
        None => format!("/admin/{}/new", e.key),
    };
    let err_html = if error.is_empty() {
        String::new()
    } else {
        format!("<div class=\"alert err\">{}</div>", esc(error))
    };
    let body = format!(
        r#"<h1>{verb} {title}</h1>
<p class="sub"><a href="/admin/{key}">← Kembali ke daftar {title}</a></p>
{err}
<div class="panel">
<form method="post" action="{action}">
<input type="hidden" name="csrf" value="{csrf}">
<div class="form-grid">{fields}</div>
<button class="btn" type="submit">Simpan</button>
<a class="btn ghost" href="/admin/{key}">Batal</a>
</form>
</div>"#,
        verb = if id.is_some() { "Edit" } else { "Tambah" },
        title = e.title,
        key = e.key,
        err = err_html,
        action = action,
        csrf = esc(&session.csrf),
        fields = fields_html,
    );
    admin_layout(s, session, e.title, e.key, &body)
}

/// Simpan entity (insert/update). Kembalikan Err(pesan) bila gagal.
pub fn entity_save(
    conn: &Connection,
    e: &Entity,
    id: Option<i64>,
    form: &HashMap<String, String>,
) -> Result<(), String> {
    let mut cols: Vec<&str> = Vec::new();
    let mut values: Vec<Value> = Vec::new();
    for field in &e.fields {
        let raw = form.get(field.name).cloned().unwrap_or_default();
        let value = match field.kind {
            Kind::Checkbox => Value::Integer(if raw == "1" { 1 } else { 0 }),
            Kind::Number => {
                if raw.trim().is_empty() {
                    Value::Integer(0)
                } else {
                    Value::Integer(raw.trim().parse::<i64>().map_err(|_| format!("{} harus angka", field.label))?)
                }
            }
            Kind::Price => {
                if raw.trim().is_empty() {
                    Value::Null
                } else {
                    Value::Real(raw.trim().parse::<f64>().map_err(|_| format!("{} harus angka", field.label))?)
                }
            }
            Kind::SelectCats(_) => {
                if raw.trim().is_empty() {
                    Value::Null
                } else {
                    Value::Integer(raw.trim().parse::<i64>().unwrap_or(0))
                }
            }
            _ => {
                if raw.trim().is_empty() && (field.name == "project_date" || field.name == "end_date" || field.name == "start_date") {
                    Value::Null
                } else {
                    Value::Text(raw.trim().to_string())
                }
            }
        };
        cols.push(field.name);
        values.push(value);
    }
    // slug otomatis
    if let Some(from) = e.slug_from {
        if let Some(pos) = cols.iter().position(|c| *c == "slug") {
            let slug_empty = matches!(&values[pos], Value::Text(t) if t.is_empty());
            if slug_empty {
                let base = form.get(from).cloned().unwrap_or_default();
                let mut slug = slugify(&base);
                if slug.is_empty() {
                    slug = format!("item-{}", crate::util::now_unix());
                }
                // pastikan unik
                let mut candidate = slug.clone();
                let mut n = 2;
                loop {
                    let exists = match id {
                        Some(i) => count(
                            conn,
                            &format!("SELECT COUNT(*) FROM {} WHERE slug = ?1 AND id != ?2", e.table),
                            &[&candidate, &i],
                        ),
                        None => count(
                            conn,
                            &format!("SELECT COUNT(*) FROM {} WHERE slug = ?1", e.table),
                            &[&candidate],
                        ),
                    };
                    if exists == 0 {
                        break;
                    }
                    candidate = format!("{}-{}", slug, n);
                    n += 1;
                }
                values[pos] = Value::Text(candidate);
            }
        }
    }
    // blog: published_at saat status published
    let mut extra_sql = String::new();
    if e.table == "blogs" {
        let status = form.get("status").map(|s| s.as_str()).unwrap_or("draft");
        if status == "published" {
            extra_sql = ", published_at = COALESCE(published_at, datetime('now'))".to_string();
        }
    }
    let result = match id {
        Some(i) => {
            let sets = cols
                .iter()
                .map(|c| format!("{} = ?", c))
                .collect::<Vec<_>>()
                .join(", ");
            let sql = format!(
                "UPDATE {} SET {}{} WHERE id = ?",
                e.table, sets, extra_sql
            );
            let mut args: Vec<&dyn rusqlite::ToSql> =
                values.iter().map(|v| v as &dyn rusqlite::ToSql).collect();
            args.push(&i);
            conn.execute(&sql, args.as_slice())
        }
        None => {
            let placeholders = cols.iter().map(|_| "?").collect::<Vec<_>>().join(", ");
            let sql = format!(
                "INSERT INTO {} ({}) VALUES ({})",
                e.table,
                cols.join(", "),
                placeholders
            );
            let args: Vec<&dyn rusqlite::ToSql> =
                values.iter().map(|v| v as &dyn rusqlite::ToSql).collect();
            let r = conn.execute(&sql, args.as_slice());
            if r.is_ok() && e.table == "blogs" && form.get("status").map(|s| s.as_str()) == Some("published") {
                conn.execute(
                    "UPDATE blogs SET published_at = datetime('now') WHERE id = last_insert_rowid()",
                    [],
                )
                .ok();
            }
            r
        }
    };
    result.map(|_| ()).map_err(|err| format!("Gagal menyimpan: {}", err))
}

pub fn entity_delete(conn: &Connection, e: &Entity, id: i64) {
    conn.execute(
        &format!("DELETE FROM {} WHERE id = ?1", e.table),
        params![id],
    )
    .ok();
}

// ---------------- pesan & komentar ----------------

pub fn messages_list(conn: &Connection, s: &Settings, session: &Session) -> String {
    let rows = query_rows(conn, "SELECT * FROM contacts ORDER BY created_at DESC", &[]);
    let body_rows = rows
        .iter()
        .map(|r| {
            let id = v_i64(r, "id");
            format!(
                "<tr><td>{}{}<br><small style=\"color:var(--muted)\">{}</small></td><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
                if v_i64(r, "is_read") == 0 { "<span class=\"unread-dot\"></span>" } else { "" },
                esc(&v_str(r, "name")),
                esc(&v_str(r, "email")),
                esc(&excerpt(&v_str(r, "subject"), 50)),
                esc(&format_date_id(&v_str(r, "created_at"))),
                if v_i64(r, "is_replied") == 1 {
                    "<span class=\"pill green\">Dibalas</span>"
                } else {
                    "<span class=\"pill gray\">Belum</span>"
                },
                row_actions(
                    &session.csrf,
                    vec![
                        RowAction {
                            label: "Buka",
                            icon: "eye",
                            href: Some(format!("/admin/messages/{}", id)),
                            post: None,
                            danger: false,
                        },
                        RowAction {
                            label: "Hapus",
                            icon: "trash-2",
                            href: None,
                            post: Some((
                                format!("/admin/messages/{}/delete", id),
                                Some("Hapus pesan ini?"),
                            )),
                            danger: true,
                        },
                    ],
                )
            )
        })
        .collect::<Vec<_>>()
        .join("");
    let body = format!(
        "<h1>Pesan Masuk</h1><p class=\"sub\">{} pesan dari form kontak.</p><table class=\"list\"><tr><th>Pengirim</th><th>Subjek</th><th>Tanggal</th><th>Status</th><th>Aksi</th></tr>{}</table>",
        rows.len(),
        if body_rows.is_empty() {
            "<tr><td colspan=\"5\">Belum ada pesan.</td></tr>".to_string()
        } else {
            body_rows
        }
    );
    admin_layout(s, session, "Pesan Masuk", "messages", &body)
}

pub fn message_view(conn: &Connection, s: &Settings, session: &Session, id: i64) -> Option<String> {
    let row = query_one(conn, "SELECT * FROM contacts WHERE id = ?1", &[&id])?;
    conn.execute(
        "UPDATE contacts SET is_read = 1 WHERE id = ?1",
        params![id],
    )
    .ok();
    let body = format!(
        r#"<h1>{subject}</h1>
<p class="sub"><a href="/admin/messages">← Kembali ke Pesan Masuk</a></p>
<div class="panel">
<p><b>Dari:</b> {name} &lt;{email}&gt;{phone}</p>
<p><b>Tanggal:</b> {date}</p>
<hr style="border:none;border-top:1px solid var(--border);margin:18px 0">
<p style="white-space:pre-wrap">{message}</p>
<div class="mt" style="display:flex;gap:10px;flex-wrap:wrap">
<a class="btn" href="mailto:{email}?subject=Re: {subject}">Balas via Email</a>
<form method="post" action="/admin/messages/{id}/replied">
<input type="hidden" name="csrf" value="{csrf}">
<button class="btn ghost" type="submit">{replied_label}</button>
</form>
<form method="post" action="/admin/messages/{id}/delete" onsubmit="return confirm('Hapus pesan ini?')">
<input type="hidden" name="csrf" value="{csrf}">
<button class="btn danger" type="submit">Hapus</button>
</form>
</div>
</div>"#,
        subject = esc(&v_str(&row, "subject")),
        name = esc(&v_str(&row, "name")),
        email = esc(&v_str(&row, "email")),
        phone = if v_str(&row, "phone").is_empty() {
            String::new()
        } else {
            format!(" · {} {}", icon("phone", 15), esc(&v_str(&row, "phone")))
        },
        date = esc(&format_date_id(&v_str(&row, "created_at"))),
        message = esc(&v_str(&row, "message")),
        id = id,
        csrf = esc(&session.csrf),
        replied_label = if v_i64(&row, "is_replied") == 1 {
            "Tandai Belum Dibalas"
        } else {
            "Tandai Sudah Dibalas"
        },
    );
    Some(admin_layout(s, session, "Pesan", "messages", &body))
}

pub fn comments_list(conn: &Connection, s: &Settings, session: &Session) -> String {
    let rows = query_rows(
        conn,
        "SELECT c.*, b.title AS blog_title, b.slug AS blog_slug FROM comments c JOIN blogs b ON b.id = c.blog_id ORDER BY c.is_approved ASC, c.created_at DESC",
        &[],
    );
    let body_rows = rows
        .iter()
        .map(|r| {
            let approved = v_i64(r, "is_approved") == 1;
            let id = v_i64(r, "id");
            let mut actions = Vec::new();
            if !approved {
                actions.push(RowAction {
                    label: "Setujui",
                    icon: "circle-check",
                    href: None,
                    post: Some((format!("/admin/comments/{}/approve", id), None)),
                    danger: false,
                });
            }
            actions.push(RowAction {
                label: "Hapus",
                icon: "trash-2",
                href: None,
                post: Some((
                    format!("/admin/comments/{}/delete", id),
                    Some("Hapus komentar ini?"),
                )),
                danger: true,
            });
            format!(
                "<tr><td><b>{}</b><br><small style=\"color:var(--muted)\">{}</small></td><td>{}<br><small style=\"color:var(--muted)\">di <a href=\"/blog/{}\" target=\"_blank\">{}</a> · {}</small></td><td>{}</td><td>{}</td></tr>",
                esc(&v_str(r, "name")),
                esc(&v_str(r, "email")),
                esc(&excerpt(&v_str(r, "content"), 140)),
                esc(&v_str(r, "blog_slug")),
                esc(&excerpt(&v_str(r, "blog_title"), 40)),
                esc(&format_date_id(&v_str(r, "created_at"))),
                if approved {
                    "<span class=\"pill green\">Tampil</span>"
                } else {
                    "<span class=\"pill\">Menunggu</span>"
                },
                row_actions(&session.csrf, actions)
            )
        })
        .collect::<Vec<_>>()
        .join("");
    let body = format!(
        "<h1>Komentar</h1><p class=\"sub\">Moderasi komentar blog. Komentar baru harus disetujui dulu sebelum tampil.</p><table class=\"list\"><tr><th>Pengirim</th><th>Komentar</th><th>Status</th><th>Aksi</th></tr>{}</table>",
        if body_rows.is_empty() {
            "<tr><td colspan=\"4\">Belum ada komentar.</td></tr>".to_string()
        } else {
            body_rows
        }
    );
    admin_layout(s, session, "Komentar", "comments", &body)
}

// ---------------- pengaturan & password ----------------

const SETTING_FIELDS: &[(&str, &str, bool)] = &[
    ("site_name", "Nama Situs", false),
    ("site_tagline", "Tagline Situs", false),
    ("site_description", "Deskripsi Situs (SEO)", true),
    ("owner_name", "Nama Pemilik", false),
    ("owner_title", "Jabatan/Title", false),
    ("owner_email", "Email", false),
    ("owner_phone", "Telepon", false),
    ("owner_address", "Alamat", false),
    ("owner_bio", "Bio", true),
    ("owner_avatar", "URL Foto Profil", false),
    ("hero_title", "Judul Hero", false),
    ("hero_subtitle", "Subjudul Hero", false),
    ("hero_description", "Deskripsi Hero", true),
    ("hero_typing_texts", "Teks Typing (pisah koma)", false),
    ("stats_projects", "Statistik: Proyek", false),
    ("stats_clients", "Statistik: Klien", false),
    ("stats_experience", "Statistik: Tahun Pengalaman", false),
    ("stats_awards", "Statistik: Penghargaan", false),
    ("social_github", "GitHub URL", false),
    ("social_linkedin", "LinkedIn URL", false),
    ("social_twitter", "Twitter URL", false),
    ("social_instagram", "Instagram URL", false),
    ("whatsapp_number", "Nomor WhatsApp (628…)", false),
    ("whatsapp_message", "Pesan Default WhatsApp", false),
    ("footer_text", "Teks Footer", false),
];

pub fn settings_page(s: &Settings, session: &Session, flash: &str) -> String {
    let fields = SETTING_FIELDS
        .iter()
        .map(|(key, label, textarea)| {
            let v = s.get(*key).cloned().unwrap_or_default();
            if *textarea {
                format!(
                    "<div class=\"field full\"><label>{}</label><textarea name=\"{}\" style=\"min-height:90px\">{}</textarea></div>",
                    label,
                    key,
                    esc(&v)
                )
            } else {
                format!(
                    "<div class=\"field\"><label>{}</label><input type=\"text\" name=\"{}\" value=\"{}\"></div>",
                    label,
                    key,
                    esc(&v)
                )
            }
        })
        .collect::<Vec<_>>()
        .join("");
    let maintenance = s.get("maintenance_mode").map(|v| v == "1").unwrap_or(false);
    let flash_html = if flash.is_empty() {
        String::new()
    } else {
        format!("<div class=\"alert ok\">{}</div>", esc(flash))
    };
    let body = format!(
        r#"<h1>Pengaturan</h1>
<p class="sub">Konten dan identitas website.</p>
{flash}
<div class="panel">
<form method="post" action="/admin/settings">
<input type="hidden" name="csrf" value="{csrf}">
<div class="form-grid">{fields}</div>
<div class="field">
<label class="check"><input type="checkbox" name="maintenance_mode" value="1"{maint_checked}> Mode Maintenance (website publik menampilkan halaman perawatan)</label>
</div>
<button class="btn" type="submit">Simpan Pengaturan</button>
</form>
</div>"#,
        flash = flash_html,
        csrf = esc(&session.csrf),
        fields = fields,
        maint_checked = if maintenance { " checked" } else { "" },
    );
    admin_layout(s, session, "Pengaturan", "settings", &body)
}

pub fn settings_save(conn: &Connection, form: &HashMap<String, String>) {
    for (key, _, _) in SETTING_FIELDS {
        if let Some(v) = form.get(*key) {
            conn.execute(
                "INSERT INTO settings (setting_key, setting_value) VALUES (?1, ?2) \
                 ON CONFLICT(setting_key) DO UPDATE SET setting_value = ?2, updated_at = datetime('now')",
                params![key, v.trim()],
            )
            .ok();
        }
    }
    let maintenance = if form.get("maintenance_mode").map(|v| v == "1").unwrap_or(false) {
        "1"
    } else {
        "0"
    };
    conn.execute(
        "INSERT INTO settings (setting_key, setting_value) VALUES ('maintenance_mode', ?1) \
         ON CONFLICT(setting_key) DO UPDATE SET setting_value = ?1, updated_at = datetime('now')",
        params![maintenance],
    )
    .ok();
}

pub fn change_password_page(s: &Settings, session: &Session, flash: &str, error: &str) -> String {
    let msg = if !error.is_empty() {
        format!("<div class=\"alert err\">{}</div>", esc(error))
    } else if !flash.is_empty() {
        format!("<div class=\"alert ok\">{}</div>", esc(flash))
    } else {
        String::new()
    };
    let body = format!(
        r#"<h1>Ganti Password</h1>
<p class="sub">Untuk akun <b>{user}</b>.</p>
<div class="panel" style="max-width:480px">
{msg}
<form method="post" action="/admin/change-password">
<input type="hidden" name="csrf" value="{csrf}">
<div class="field"><label>Password Lama</label><input type="password" name="old_password" required autocomplete="current-password"></div>
<div class="field"><label>Password Baru (min. 8 karakter)</label><input type="password" name="new_password" required minlength="8" autocomplete="new-password"></div>
<div class="field"><label>Ulangi Password Baru</label><input type="password" name="confirm_password" required minlength="8" autocomplete="new-password"></div>
<button class="btn" type="submit">Ganti Password</button>
</form>
</div>"#,
        user = esc(&session.username),
        msg = msg,
        csrf = esc(&session.csrf),
    );
    admin_layout(s, session, "Ganti Password", "password", &body)
}
