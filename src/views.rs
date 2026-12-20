use rusqlite::Connection;
use std::collections::HashMap;

use crate::db::{query_one, query_rows, setting, v_f64, v_i64, v_str, Row};
use crate::icons::{has_icon, icon, icon_filled};
use crate::util::{esc, excerpt, format_date_id, render_content, rupiah};

pub type Settings = HashMap<String, String>;

fn nav_link(active: &str, key: &str, href: &str, label: &str) -> String {
    let cls = if active == key { " class=\"active\"" } else { "" };
    format!("<a href=\"{}\"{}>{}</a>", href, cls, label)
}

pub fn layout(s: &Settings, title: &str, desc: &str, active: &str, body: &str) -> String {
    let site_name = setting(s, "site_name", "Aldi Portfolio");
    let owner = setting(s, "owner_name", "Aldi");
    let wa = setting(s, "whatsapp_number", "");
    let wa_msg = setting(s, "whatsapp_message", "Hello!");
    let wa_float = if wa.is_empty() {
        String::new()
    } else {
        format!(
            "<a class=\"wa-float\" href=\"https://wa.me/{}?text={}\" target=\"_blank\" rel=\"noopener\" aria-label=\"Chat WhatsApp\">{}</a>",
            esc(wa),
            esc(&wa_msg.replace(' ', "%20")),
            icon("message-circle", 27)
        )
    };
    let socials = [
        ("social_github", "github", "GitHub"),
        ("social_linkedin", "linkedin", "LinkedIn"),
        ("social_twitter", "twitter", "Twitter"),
        ("social_instagram", "instagram", "Instagram"),
    ]
    .iter()
    .filter_map(|(k, ic, label)| {
        let url = setting(s, k, "");
        if url.is_empty() {
            None
        } else {
            Some(format!(
                "<a class=\"social-link\" href=\"{}\" target=\"_blank\" rel=\"noopener\" aria-label=\"{}\">{}</a>",
                esc(url),
                label,
                icon(ic, 18)
            ))
        }
    })
    .collect::<Vec<_>>()
    .join("");

    let full_title = if active == "home" {
        format!("{} — {}", owner, setting(s, "owner_title", "Software Developer"))
    } else {
        format!("{} — {}", title, site_name)
    };
    format!(
        r#"<!DOCTYPE html>
<html lang="id">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{full_title}</title>
<meta name="description" content="{desc}">
<meta property="og:title" content="{full_title}">
<meta property="og:description" content="{desc}">
<meta property="og:type" content="website">
<link rel="icon" href="/favicon.svg" type="image/svg+xml">
<link rel="preconnect" href="https://fonts.googleapis.com">
<link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
<link href="https://fonts.googleapis.com/css2?family=Inter:wght@300;400;500;600;700;800;900&family=JetBrains+Mono:wght@400;500;600&display=swap" rel="stylesheet">
<link rel="stylesheet" href="/assets/style.css">
<script>try{{document.documentElement.dataset.theme=localStorage.getItem('theme')||'dark';}}catch(e){{document.documentElement.dataset.theme='dark';}}</script>
</head>
<body>
<header class="nav" id="navbar"><div class="container nav-inner">
<a class="logo" href="/">{owner}<span>.</span></a>
<button class="burger" onclick="document.getElementById('menu').classList.toggle('open')" aria-label="Menu">{burger}</button>
<nav class="menu" id="menu">
{nav}
</nav>
</div></header>
<main>{body}</main>
<footer class="site"><div class="container">
<div class="foot-grid">
<div>
<a class="footer-brand" href="/">{owner}<span>.</span></a>
<p>{tagline}</p>
<div class="footer-social">{socials}</div>
</div>
<div><h4>Navigasi</h4><ul>
<li><a href="/">Beranda</a></li>
<li><a href="/about">Tentang</a></li>
<li><a href="/portfolio">Portofolio</a></li>
<li><a href="/blog">Blog</a></li>
</ul></div>
<div><h4>Layanan</h4><ul>
<li><a href="/services">Semua Layanan</a></li>
<li><a href="/portfolio">Portofolio</a></li>
<li><a href="/contact">Hubungi Saya</a></li>
</ul></div>
<div><h4>Newsletter</h4>
<p>Dapatkan update tulisan dan proyek terbaru langsung ke email Anda.</p>
<form class="newsletter" method="post" action="/newsletter">
<input type="email" name="email" placeholder="Alamat email" required>
<button type="submit" aria-label="Berlangganan">{send}</button>
</form>
</div>
</div>
<div class="foot-bottom">
<span>{footer}</span>
<span>{zap} Dibangun dengan Rust — satu binary ringan.</span>
</div>
</div></footer>
<button class="theme-toggle" onclick="toggleTheme()" aria-label="Ganti tema"><span class="ic-moon">{moon}</span><span class="ic-sun">{sun}</span></button>
<button class="back-top" id="backTop" onclick="window.scrollTo({{top:0,behavior:'smooth'}})" aria-label="Kembali ke atas">{up}</button>
{wa_float}
<script>
function toggleTheme(){{var h=document.documentElement;var t=h.dataset.theme==='dark'?'light':'dark';h.dataset.theme=t;try{{localStorage.setItem('theme',t)}}catch(e){{}}}}
window.addEventListener('scroll',function(){{
  document.getElementById('navbar').classList.toggle('scrolled',window.scrollY>40);
  document.getElementById('backTop').classList.toggle('visible',window.scrollY>500);
}});
document.querySelectorAll('#menu a').forEach(function(a){{a.addEventListener('click',function(){{document.getElementById('menu').classList.remove('open')}})}});
</script>
</body>
</html>"#,
        full_title = esc(&full_title),
        desc = esc(desc),
        owner = esc(owner),
        nav = [
            nav_link(active, "home", "/", "Beranda"),
            nav_link(active, "about", "/about", "Tentang"),
            nav_link(active, "portfolio", "/portfolio", "Portofolio"),
            nav_link(active, "blog", "/blog", "Blog"),
            nav_link(active, "services", "/services", "Layanan"),
            nav_link(active, "contact", "/contact", "Kontak"),
        ]
        .join(""),
        tagline = esc(setting(s, "site_tagline", "")),
        socials = socials,
        footer = esc(setting(s, "footer_text", "")),
        wa_float = wa_float,
        burger = icon("menu", 24),
        moon = icon("moon", 20),
        sun = icon("sun", 20),
        zap = icon("zap", 14),
        send = icon("send", 18),
        up = icon("arrow-up", 20),
        body = body,
    )
}

fn thumb(row: &Row, icon_name: &str, badge: &str) -> String {
    let t = v_str(row, "thumbnail");
    let badge_html = if badge.is_empty() {
        String::new()
    } else {
        format!("<span class=\"thumb-badge\">{}</span>", esc(badge))
    };
    if t.is_empty() {
        format!("<div class=\"thumb\">{}{}</div>", badge_html, icon(icon_name, 54))
    } else {
        format!(
            "<div class=\"thumb\">{}<img src=\"{}\" alt=\"{}\" loading=\"lazy\"></div>",
            badge_html,
            esc(&t),
            esc(&v_str(row, "title"))
        )
    }
}

pub fn project_card(row: &Row) -> String {
    let techs = v_str(row, "technologies")
        .split(',')
        .filter(|t| !t.trim().is_empty())
        .take(4)
        .map(|t| crate::tech_icons::tech_chip(t.trim()))
        .collect::<Vec<_>>()
        .join("");
    let cat = v_str(row, "category_name");
    let cat_html = if cat.is_empty() {
        String::new()
    } else {
        format!("<div class=\"cat\">{}</div>", esc(&cat))
    };
    format!(
        r#"<article class="card">{thumb}<div class="body">
{cat}
<h3><a href="/portfolio/{slug}">{title}</a></h3>
<p>{desc}</p>
<div>{techs}</div>
<div class="meta"><span>{eye} {views}</span><a href="/portfolio/{slug}">Lihat detail {arrow}</a></div>
</div></article>"#,
        thumb = thumb(row, "folder-git-2", &cat),
        cat = cat_html,
        slug = esc(&v_str(row, "slug")),
        title = esc(&v_str(row, "title")),
        desc = esc(&excerpt(
            &{
                let sd = v_str(row, "short_description");
                if sd.is_empty() {
                    v_str(row, "description")
                } else {
                    sd
                }
            },
            120
        )),
        techs = techs,
        views = v_i64(row, "views"),
        eye = icon("eye", 15),
        arrow = icon("arrow-right", 15),
    )
}

pub fn blog_card(row: &Row) -> String {
    let cat = v_str(row, "category_name");
    format!(
        r#"<article class="card">{thumb}<div class="body">
<div class="meta" style="margin:0;padding:0;justify-content:flex-start;gap:16px"><span>{cal} {date}</span><span>{eye} {views}</span></div>
<h3><a href="/blog/{slug}">{title}</a></h3>
<p>{desc}</p>
<div class="meta"><a href="/blog/{slug}">Baca selengkapnya {arrow}</a></div>
</div></article>"#,
        thumb = thumb(row, "newspaper", &cat),
        slug = esc(&v_str(row, "slug")),
        title = esc(&v_str(row, "title")),
        desc = esc(&excerpt(
            &{
                let ex = v_str(row, "excerpt");
                if ex.is_empty() {
                    v_str(row, "content")
                } else {
                    ex
                }
            },
            130
        )),
        date = esc(&format_date_id(&v_str(row, "published_at"))),
        views = v_i64(row, "views"),
        cal = icon("calendar", 15),
        eye = icon("eye", 15),
        arrow = icon("arrow-right", 15),
    )
}

const PROJECT_SELECT: &str = "SELECT p.*, c.name AS category_name FROM projects p LEFT JOIN categories c ON c.id = p.category_id";
const BLOG_SELECT: &str = "SELECT b.*, c.name AS category_name FROM blogs b LEFT JOIN categories c ON c.id = b.category_id";

pub fn home(conn: &Connection, s: &Settings) -> String {
    let featured = query_rows(
        conn,
        &format!(
            "{} WHERE p.is_active = 1 ORDER BY p.is_featured DESC, p.sort_order, p.id DESC LIMIT 6",
            PROJECT_SELECT
        ),
        &[],
    );
    let posts = query_rows(
        conn,
        &format!(
            "{} WHERE b.status = 'published' ORDER BY b.published_at DESC LIMIT 3",
            BLOG_SELECT
        ),
        &[],
    );
    let testimonials = query_rows(
        conn,
        "SELECT * FROM testimonials WHERE is_active = 1 ORDER BY sort_order, id LIMIT 3",
        &[],
    );
    let skills = query_rows(
        conn,
        "SELECT * FROM skills WHERE is_active = 1 ORDER BY sort_order, id LIMIT 8",
        &[],
    );

    let typing: Vec<String> = setting(s, "hero_typing_texts", "")
        .split(',')
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty())
        .collect();
    let typing_js = typing
        .iter()
        .map(|t| format!("{:?}", t))
        .collect::<Vec<_>>()
        .join(",");

    let subtitle_raw = setting(s, "hero_subtitle", "");
    let hero_badge = if subtitle_raw.trim().is_empty() {
        String::new()
    } else {
        format!(
            "<div class=\"hero-badge\"><span class=\"badge-dot\"></span>{}</div>",
            esc(subtitle_raw)
        )
    };

    let stat = |icon_name: &str, key: &str, label: &str| {
        format!(
            "<div class=\"stat\">{}<b>{}+</b><span>{}</span></div>",
            icon(icon_name, 28),
            esc(setting(s, key, "0")),
            label
        )
    };

    let body = format!(
        r#"
<section class="hero">
<div class="hero-clouds"><div class="cloud cloud-1"></div><div class="cloud cloud-2"></div><div class="cloud cloud-3"></div><div class="cloud cloud-4"></div><div class="cloud cloud-5"></div></div>
<div class="container"><div class="hero-content">
{hero_badge}
<h1>{hero_title}</h1>
<div class="typing"><b id="typed"></b><span class="cursor">|</span></div>
<p class="desc">{hero_desc}</p>
<div class="hero-buttons">
<a class="btn lg" href="/portfolio">Lihat Portofolio</a>
<a class="btn ghost lg" href="/contact">Hubungi Saya</a>
</div>
<div class="hero-social">{socials}</div>
</div></div>
<div class="hero-scroll"><span>Scroll</span>{chev}</div>
</section>

<section class="stats-section"><div class="container">
<div class="stats">{stats}</div>
</div></section>

<section class="block"><div class="container">
<div class="section-head"><div class="kicker">Portofolio</div><h2>Proyek Pilihan</h2>
<p>Beberapa proyek terbaik yang pernah saya kerjakan.</p></div>
<div class="grid">{projects}</div>
<div class="section-foot"><a class="btn ghost" href="/portfolio">Semua Proyek</a></div>
</div></section>

<section class="block alt"><div class="container">
<div class="section-head"><div class="kicker">Keahlian</div><h2>Skill Utama</h2></div>
<div class="skills">{skills}</div>
</div></section>

{testimonials_section}

<section class="block alt"><div class="container">
<div class="section-head"><div class="kicker">Blog</div><h2>Tulisan Terbaru</h2></div>
<div class="grid">{posts}</div>
<div class="section-foot"><a class="btn ghost" href="/blog">Semua Tulisan</a></div>
</div></section>

<section class="block"><div class="container">
<div class="cta-card">
<h2>Punya Proyek dalam Pikiran?</h2>
<p>Mari wujudkan ide Anda menjadi produk digital yang berkualitas. Konsultasi gratis, tanpa komitmen.</p>
<div class="cta-buttons">
<a class="btn lg" href="/contact">Mulai Proyek</a>
<a class="btn ghost lg" href="/services">Lihat Layanan</a>
</div>
</div>
</div></section>
<script>
(function(){{
  var words=[{typing_js}]; if(!words.length) return;
  var el=document.getElementById('typed'), wi=0, ci=0, del=false;
  function tick(){{
    var w=words[wi];
    el.textContent=w.slice(0,ci);
    if(!del){{ ci++; if(ci>w.length){{del=true; return setTimeout(tick,1600);}} }}
    else{{ ci--; if(ci===0){{del=false; wi=(wi+1)%words.length;}} }}
    setTimeout(tick, del?38:75);
  }}
  tick();
}})();
</script>"#,
        socials = [
            ("social_github", "github", "GitHub"),
            ("social_linkedin", "linkedin", "LinkedIn"),
            ("social_twitter", "twitter", "Twitter"),
            ("social_instagram", "instagram", "Instagram"),
        ]
        .iter()
        .filter_map(|(k, ic, label)| {
            let url = setting(s, k, "");
            if url.is_empty() {
                None
            } else {
                Some(format!(
                    "<a class=\"social-link\" href=\"{}\" target=\"_blank\" rel=\"noopener\" aria-label=\"{}\">{}</a>",
                    esc(url),
                    label,
                    icon(ic, 18)
                ))
            }
        })
        .collect::<Vec<_>>()
        .join(""),
        chev = icon("chevron-down", 20),
        hero_badge = hero_badge,
        hero_title = esc(setting(s, "hero_title", "Hi, I am Aldi")),
        hero_desc = esc(setting(s, "hero_description", "")),
        stats = [
            stat("folder-git-2", "stats_projects", "Proyek Dibangun"),
            stat("rocket", "stats_clients", "Produk Live"),
            stat("layers", "stats_experience", "Teknologi Inti"),
            stat("github", "stats_awards", "Repo GitHub"),
        ]
        .join(""),
        projects = featured.iter().map(project_card).collect::<Vec<_>>().join(""),
        skills = skills
            .iter()
            .map(|r| {
                format!(
                    "<div class=\"skill\"><div class=\"head\"><b class=\"skill-name\">{}<span>{}</span></b><span>{}%</span></div><div class=\"bar\"><i style=\"width:{}%\"></i></div></div>",
                    crate::tech_icons::skill_icons(&v_str(r, "name"), 20),
                    esc(&v_str(r, "name")),
                    v_i64(r, "percentage"),
                    v_i64(r, "percentage").clamp(0, 100)
                )
            })
            .collect::<Vec<_>>()
            .join(""),
        testimonials_section = if testimonials.is_empty() {
            String::new()
        } else {
            format!(
                "<section class=\"block\"><div class=\"container\">\n<div class=\"section-head\"><div class=\"kicker\">Testimoni</div><h2>Kata Klien</h2></div>\n<div class=\"grid\">{}</div>\n</div></section>",
                testimonials
                    .iter()
                    .map(|r| {
                        let rating = v_i64(r, "rating").clamp(0, 5);
                        let stars = icon_filled("star", 16).repeat(rating as usize)
                            + &format!("<span class=\"empty\">{}</span>", icon("star", 16))
                                .repeat((5 - rating) as usize);
                        let initial = v_str(r, "client_name")
                            .chars()
                            .next()
                            .unwrap_or('K')
                            .to_uppercase()
                            .to_string();
                        format!(
                            "<article class=\"card testi\"><div class=\"stars\">{}</div><p>“{}”</p><div class=\"who\"><div class=\"avatar\">{}</div><div><b>{}</b><span>{}{}</span></div></div></article>",
                            stars,
                            esc(&v_str(r, "content")),
                            esc(&initial),
                            esc(&v_str(r, "client_name")),
                            esc(&v_str(r, "client_position")),
                            if v_str(r, "client_company").is_empty() {
                                String::new()
                            } else {
                                format!(", {}", esc(&v_str(r, "client_company")))
                            }
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("")
            )
        },
        posts = posts.iter().map(blog_card).collect::<Vec<_>>().join(""),
        typing_js = typing_js,
    );
    layout(
        s,
        setting(s, "site_tagline", "Beranda"),
        setting(s, "site_description", ""),
        "home",
        &body,
    )
}

pub fn about(conn: &Connection, s: &Settings) -> String {
    let skills = query_rows(
        conn,
        "SELECT * FROM skills WHERE is_active = 1 ORDER BY sort_order, id",
        &[],
    );
    let experience = query_rows(
        conn,
        "SELECT * FROM experience ORDER BY sort_order, start_date DESC",
        &[],
    );
    let avatar = setting(s, "owner_avatar", "");
    let avatar_html = if avatar.is_empty() {
        String::new()
    } else {
        format!(
            "<img src=\"{}\" alt=\"{}\" style=\"width:170px;height:170px;object-fit:cover;border-radius:50%;margin:0 auto 22px;border:4px solid var(--accent)\">",
            esc(avatar),
            esc(setting(s, "owner_name", ""))
        )
    };
    let body = format!(
        r#"
<section class="page-head"><div class="container">
{avatar}
<h1>Tentang Saya</h1>
<p><b>{name}</b> — {title}</p>
</div></section>
<section class="block"><div class="container">
<div class="article"><p class="prose">{bio}</p>
<div class="grid two mt">
<div class="info-card">{mail}<h3>Email</h3><p>{email}</p></div>
<div class="info-card">{pin}<h3>Lokasi</h3><p>{address}</p></div>
</div></div>
</div></section>
<section class="block alt"><div class="container">
<div class="section-head"><div class="kicker">Keahlian</div><h2>Skill &amp; Teknologi</h2></div>
<div class="skills">{skills}</div>
</div></section>
<section class="block"><div class="container">
<div class="section-head"><div class="kicker">Perjalanan</div><h2>Pengalaman &amp; Pendidikan</h2></div>
<div class="timeline">{timeline}</div>
</div></section>"#,
        avatar = avatar_html,
        name = esc(setting(s, "owner_name", "Aldi")),
        title = esc(setting(s, "owner_title", "")),
        bio = esc(setting(s, "owner_bio", "")),
        email = esc(setting(s, "owner_email", "")),
        address = esc(setting(s, "owner_address", "")),
        mail = icon("mail", 32),
        pin = icon("map-pin", 32),
        skills = skills
            .iter()
            .map(|r| {
                format!(
                    "<div class=\"skill\"><div class=\"head\"><b class=\"skill-name\">{}<span>{}</span></b><span>{}%</span></div><div class=\"bar\"><i style=\"width:{}%\"></i></div></div>",
                    crate::tech_icons::skill_icons(&v_str(r, "name"), 20),
                    esc(&v_str(r, "name")),
                    v_i64(r, "percentage"),
                    v_i64(r, "percentage").clamp(0, 100)
                )
            })
            .collect::<Vec<_>>()
            .join(""),
        timeline = experience
            .iter()
            .map(|r| {
                let end = if v_i64(r, "is_current") == 1 {
                    "Sekarang".to_string()
                } else {
                    format_date_id(&v_str(r, "end_date"))
                };
                format!(
                    "<div class=\"tl-item\"><div class=\"when\">{} — {}</div><h3>{}</h3><div class=\"where\">{}{}</div><p>{}</p></div>",
                    esc(&format_date_id(&v_str(r, "start_date"))),
                    esc(&end),
                    esc(&v_str(r, "title")),
                    esc(&v_str(r, "company")),
                    if v_str(r, "location").is_empty() {
                        String::new()
                    } else {
                        format!(" · {}", esc(&v_str(r, "location")))
                    },
                    esc(&v_str(r, "description"))
                )
            })
            .collect::<Vec<_>>()
            .join(""),
    );
    layout(s, "Tentang", setting(s, "owner_bio", ""), "about", &body)
}

pub fn portfolio_list(conn: &Connection, s: &Settings, cat_slug: &str) -> String {
    let cats = query_rows(
        conn,
        "SELECT * FROM categories WHERE type = 'project' AND is_active = 1 ORDER BY sort_order, id",
        &[],
    );
    let projects = if cat_slug.is_empty() {
        query_rows(
            conn,
            &format!(
                "{} WHERE p.is_active = 1 ORDER BY p.sort_order, p.id DESC",
                PROJECT_SELECT
            ),
            &[],
        )
    } else {
        query_rows(
            conn,
            &format!(
                "{} WHERE p.is_active = 1 AND c.slug = ?1 ORDER BY p.sort_order, p.id DESC",
                PROJECT_SELECT
            ),
            &[&cat_slug],
        )
    };
    let mut filters = format!(
        "<a href=\"/portfolio\"{}>Semua</a>",
        if cat_slug.is_empty() { " class=\"active\"" } else { "" }
    );
    for c in &cats {
        let slug = v_str(c, "slug");
        filters.push_str(&format!(
            "<a href=\"/portfolio?kategori={}\"{}>{}</a>",
            esc(&slug),
            if slug == cat_slug { " class=\"active\"" } else { "" },
            esc(&v_str(c, "name"))
        ));
    }
    let grid = if projects.is_empty() {
        "<p class=\"center\">Belum ada proyek di kategori ini.</p>".to_string()
    } else {
        format!(
            "<div class=\"grid\">{}</div>",
            projects.iter().map(project_card).collect::<Vec<_>>().join("")
        )
    };
    let body = format!(
        r#"<section class="page-head"><div class="container">
<h1>Portofolio</h1><p>Kumpulan proyek yang pernah saya kerjakan.</p>
</div></section>
<section class="block"><div class="container">
<div class="filters">{}</div>{}
</div></section>"#,
        filters, grid
    );
    layout(s, "Portofolio", "Kumpulan proyek pilihan", "portfolio", &body)
}

pub fn portfolio_detail(conn: &Connection, s: &Settings, slug: &str) -> Option<String> {
    let row = query_one(
        conn,
        &format!("{} WHERE p.slug = ?1 AND p.is_active = 1", PROJECT_SELECT),
        &[&slug],
    )?;
    conn.execute(
        "UPDATE projects SET views = views + 1 WHERE id = ?1",
        rusqlite::params![v_i64(&row, "id")],
    )
    .ok();
    let techs = v_str(&row, "technologies")
        .split(',')
        .filter(|t| !t.trim().is_empty())
        .map(|t| crate::tech_icons::tech_chip(t.trim()))
        .collect::<Vec<_>>()
        .join("");
    let mut links = String::new();
    if !v_str(&row, "demo_url").is_empty() {
        links.push_str(&format!(
            "<a class=\"btn\" href=\"{}\" target=\"_blank\" rel=\"noopener\">Lihat Demo</a> ",
            esc(&v_str(&row, "demo_url"))
        ));
    }
    if !v_str(&row, "github_url").is_empty() {
        links.push_str(&format!(
            "<a class=\"btn ghost\" href=\"{}\" target=\"_blank\" rel=\"noopener\">GitHub</a>",
            esc(&v_str(&row, "github_url"))
        ));
    }
    let thumb_html = if v_str(&row, "thumbnail").is_empty() {
        String::new()
    } else {
        format!(
            "<img class=\"hero-img\" src=\"{}\" alt=\"{}\">",
            esc(&v_str(&row, "thumbnail")),
            esc(&v_str(&row, "title"))
        )
    };
    let body = format!(
        r#"<section class="block" style="padding-top:130px"><div class="container"><article class="article">
<a href="/portfolio">{back} Kembali ke Portofolio</a>
<h1>{title}</h1>
<div class="meta">
{cat}
<span>{cal} {date}</span><span>{eye} {views} kali dilihat</span>{client}
</div>
{thumb}
<div class="prose">{desc}</div>
<div class="mt">{techs}</div>
<div class="mt">{links}</div>
</article></div></section>"#,
        title = esc(&v_str(&row, "title")),
        cat = if v_str(&row, "category_name").is_empty() {
            String::new()
        } else {
            format!("<span class=\"chip\">{}</span>", esc(&v_str(&row, "category_name")))
        },
        date = esc(&format_date_id(&v_str(&row, "project_date"))),
        views = v_i64(&row, "views") + 1,
        client = if v_str(&row, "client_name").is_empty() {
            String::new()
        } else {
            format!("<span>{} {}</span>", icon("handshake", 15), esc(&v_str(&row, "client_name")))
        },
        thumb = thumb_html,
        desc = render_content(&v_str(&row, "description")),
        techs = techs,
        links = links,
        back = icon("arrow-left", 16),
        cal = icon("calendar", 15),
        eye = icon("eye", 15),
    );
    Some(layout(
        s,
        &v_str(&row, "title"),
        &excerpt(&v_str(&row, "short_description"), 150),
        "portfolio",
        &body,
    ))
}

pub fn blog_list(conn: &Connection, s: &Settings, cat_slug: &str, q: &str) -> String {
    let cats = query_rows(
        conn,
        "SELECT * FROM categories WHERE type = 'blog' AND is_active = 1 ORDER BY sort_order, id",
        &[],
    );
    let like = format!("%{}%", q);
    let posts = query_rows(
        conn,
        &format!(
            "{} WHERE b.status = 'published' AND (?1 = '' OR c.slug = ?1) AND (?2 = '' OR b.title LIKE ?3 OR b.content LIKE ?3) ORDER BY b.published_at DESC",
            BLOG_SELECT
        ),
        &[&cat_slug, &q, &like],
    );
    let mut filters = format!(
        "<a href=\"/blog\"{}>Semua</a>",
        if cat_slug.is_empty() { " class=\"active\"" } else { "" }
    );
    for c in &cats {
        let slug = v_str(c, "slug");
        filters.push_str(&format!(
            "<a href=\"/blog?kategori={}\"{}>{}</a>",
            esc(&slug),
            if slug == cat_slug { " class=\"active\"" } else { "" },
            esc(&v_str(c, "name"))
        ));
    }
    let grid = if posts.is_empty() {
        "<p class=\"center\">Tidak ada tulisan yang cocok.</p>".to_string()
    } else {
        format!(
            "<div class=\"grid\">{}</div>",
            posts.iter().map(blog_card).collect::<Vec<_>>().join("")
        )
    };
    let body = format!(
        r#"<section class="page-head"><div class="container">
<h1>Blog</h1><p>Catatan, tutorial, dan tips seputar pengembangan web.</p>
<form method="get" action="/blog" style="max-width:480px;margin:26px auto 0;display:flex;gap:8px">
<input type="text" name="q" value="{q}" placeholder="Cari tulisan…" style="flex:1;padding:12px 16px;border:1px solid var(--border);border-radius:999px;background:var(--card);color:var(--text);font:inherit">
<button class="btn" type="submit">Cari</button>
</form>
</div></section>
<section class="block"><div class="container">
<div class="filters">{filters}</div>{grid}
</div></section>"#,
        q = esc(q),
        filters = filters,
        grid = grid
    );
    layout(s, "Blog", "Tulisan dan tutorial", "blog", &body)
}

pub fn blog_detail(conn: &Connection, s: &Settings, slug: &str, flash: &str) -> Option<String> {
    let row = query_one(
        conn,
        &format!("{} WHERE b.slug = ?1 AND b.status = 'published'", BLOG_SELECT),
        &[&slug],
    )?;
    conn.execute(
        "UPDATE blogs SET views = views + 1 WHERE id = ?1",
        rusqlite::params![v_i64(&row, "id")],
    )
    .ok();
    let comments = query_rows(
        conn,
        "SELECT * FROM comments WHERE blog_id = ?1 AND is_approved = 1 ORDER BY created_at",
        &[&v_i64(&row, "id")],
    );
    let tags = v_str(&row, "tags")
        .split(',')
        .filter(|t| !t.trim().is_empty())
        .map(|t| format!("<span class=\"tag\">#{}</span>", esc(t.trim())))
        .collect::<Vec<_>>()
        .join("");
    let thumb_html = if v_str(&row, "thumbnail").is_empty() {
        String::new()
    } else {
        format!(
            "<img class=\"hero-img\" src=\"{}\" alt=\"{}\">",
            esc(&v_str(&row, "thumbnail")),
            esc(&v_str(&row, "title"))
        )
    };
    let flash_html = if flash.is_empty() {
        String::new()
    } else {
        format!("<div class=\"alert ok\">{}</div>", esc(flash))
    };
    let comments_html = if comments.is_empty() {
        "<p style=\"color:var(--muted)\">Belum ada komentar. Jadilah yang pertama!</p>".to_string()
    } else {
        comments
            .iter()
            .map(|c| {
                format!(
                    "<div class=\"comment\"><span class=\"who\">{}</span><span class=\"when\">{}</span><p>{}</p></div>",
                    esc(&v_str(c, "name")),
                    esc(&format_date_id(&v_str(c, "created_at"))),
                    esc(&v_str(c, "content"))
                )
            })
            .collect::<Vec<_>>()
            .join("")
    };
    let body = format!(
        r#"<section class="block" style="padding-top:130px"><div class="container"><article class="article">
<a href="/blog">{back} Kembali ke Blog</a>
<h1>{title}</h1>
<div class="meta">{cat}<span>{cal} {date}</span><span>{eye} {views} kali dibaca</span></div>
{thumb}
<div class="prose">{content}</div>
<div class="mt">{tags}</div>
<hr style="border:none;border-top:1px solid var(--border);margin:44px 0">
<h2 style="margin-bottom:20px">Komentar ({count})</h2>
{flash}
{comments}
<h3 style="margin:30px 0 16px">Tulis Komentar</h3>
<form method="post" action="/blog/{slug}/comment">
<div class="form-grid">
<div class="field"><label>Nama *</label><input type="text" name="name" required maxlength="100"></div>
<div class="field"><label>Email *</label><input type="email" name="email" required maxlength="100"></div>
</div>
<div class="field"><label>Komentar *</label><textarea name="content" required maxlength="2000"></textarea></div>
<input type="text" name="website" style="display:none" tabindex="-1" autocomplete="off">
<button class="btn" type="submit">Kirim Komentar</button>
<p style="color:var(--muted);font-size:.88rem;margin-top:10px">Komentar tampil setelah disetujui admin.</p>
</form>
</article></div></section>"#,
        title = esc(&v_str(&row, "title")),
        cat = if v_str(&row, "category_name").is_empty() {
            String::new()
        } else {
            format!("<span class=\"chip\">{}</span>", esc(&v_str(&row, "category_name")))
        },
        date = esc(&format_date_id(&v_str(&row, "published_at"))),
        views = v_i64(&row, "views") + 1,
        thumb = thumb_html,
        content = render_content(&v_str(&row, "content")),
        tags = tags,
        count = comments.len(),
        flash = flash_html,
        comments = comments_html,
        slug = esc(slug),
        back = icon("arrow-left", 16),
        cal = icon("calendar", 15),
        eye = icon("eye", 15),
    );
    Some(layout(
        s,
        &v_str(&row, "title"),
        &excerpt(&v_str(&row, "excerpt"), 150),
        "blog",
        &body,
    ))
}

pub fn services_page(conn: &Connection, s: &Settings) -> String {
    let services = query_rows(
        conn,
        "SELECT * FROM services WHERE is_active = 1 ORDER BY sort_order, id",
        &[],
    );
    let faqs = query_rows(
        conn,
        "SELECT * FROM faqs WHERE is_active = 1 ORDER BY sort_order, id",
        &[],
    );
    let cards = services
        .iter()
        .map(|r| {
            let features = v_str(r, "features")
                .split(',')
                .filter(|f| !f.trim().is_empty())
                .map(|f| format!("<li>{}</li>", esc(f.trim())))
                .collect::<Vec<_>>()
                .join("");
            let price = v_f64(r, "price");
            let price_html = if price > 0.0 {
                format!(
                    "<div class=\"price\">{}</div><div class=\"per\">mulai dari / {}</div>",
                    rupiah(price),
                    esc(&v_str(r, "price_unit"))
                )
            } else {
                "<div class=\"price\">Hubungi saya</div>".to_string()
            };
            let badge = if v_i64(r, "is_popular") == 1 {
                format!("<span class=\"chip badge\">{} Populer</span>", icon_filled("star", 13))
            } else {
                String::new()
            };
            format!(
                r#"<article class="card service{popular}">{badge}
<div class="icon">{icon}</div>
<h3>{title}</h3>
<p>{desc}</p>
{price}
<ul>{features}</ul>
<a class="btn{btn_ghost}" href="/contact?subjek={subject}">Pesan Layanan</a>
</article>"#,
                popular = if v_i64(r, "is_popular") == 1 { " popular" } else { "" },
                badge = badge,
                icon = {
                    let i = v_str(r, "icon");
                    if has_icon(&i) {
                        icon(&i, 38)
                    } else if i.is_empty() || i.starts_with("fa") {
                        icon("code", 38)
                    } else {
                        esc(&i)
                    }
                },
                title = esc(&v_str(r, "title")),
                desc = esc(&v_str(r, "description")),
                price = price_html,
                features = features,
                btn_ghost = if v_i64(r, "is_popular") == 1 { "" } else { " ghost" },
                subject = esc(&v_str(r, "title").replace(' ', "%20")),
            )
        })
        .collect::<Vec<_>>()
        .join("");
    let faq_html = faqs
        .iter()
        .map(|r| {
            format!(
                "<details><summary>{}{}</summary><p>{}</p></details>",
                esc(&v_str(r, "question")),
                icon("chevron-down", 20),
                esc(&v_str(r, "answer"))
            )
        })
        .collect::<Vec<_>>()
        .join("");
    let body = format!(
        r#"<section class="page-head"><div class="container">
<h1>Layanan</h1><p>Apa yang bisa saya bantu untuk proyek Anda.</p>
</div></section>
<section class="block"><div class="container"><div class="grid">{}</div></div></section>
<section class="block alt"><div class="container">
<div class="section-head"><div class="kicker">FAQ</div><h2>Sering Ditanyakan</h2></div>
<div class="faq">{}</div>
</div></section>"#,
        cards, faq_html
    );
    layout(s, "Layanan", "Layanan pengembangan web", "services", &body)
}

pub fn contact_page(s: &Settings, flash: &str, subject: &str) -> String {
    let flash_html = if flash.is_empty() {
        String::new()
    } else if flash.starts_with("ERR:") {
        format!("<div class=\"alert err\">{}</div>", esc(&flash[4..]))
    } else {
        format!("<div class=\"alert ok\">{}</div>", esc(flash))
    };
    let wa = setting(s, "whatsapp_number", "");
    let wa_card = if wa.is_empty() {
        String::new()
    } else {
        format!(
            "<div class=\"info-card\">{}<h3>WhatsApp</h3><p><a href=\"https://wa.me/{}\" target=\"_blank\" rel=\"noopener\">+{}</a></p></div>",
            icon("message-circle", 32),
            esc(wa),
            esc(wa)
        )
    };
    let body = format!(
        r#"<section class="page-head"><div class="container">
<h1>Kontak</h1><p>Punya proyek atau pertanyaan? Kirim pesan, saya balas secepatnya.</p>
</div></section>
<section class="block"><div class="container"><div class="contact-grid">
<div>
<div class="info-card">{mail}<h3>Email</h3><p>{email}</p></div>
<div class="info-card">{phone_ic}<h3>Telepon</h3><p>{phone}</p></div>
<div class="info-card">{pin}<h3>Alamat</h3><p>{address}</p></div>
{wa_card}
</div>
<div class="panel">
{flash}
<form method="post" action="/contact">
<div class="form-grid">
<div class="field"><label>Nama *</label><input type="text" name="name" required maxlength="100"></div>
<div class="field"><label>Email *</label><input type="email" name="email" required maxlength="100"></div>
<div class="field"><label>Telepon</label><input type="text" name="phone" maxlength="30"></div>
<div class="field"><label>Subjek *</label><input type="text" name="subject" required maxlength="200" value="{subject}"></div>
</div>
<div class="field"><label>Pesan *</label><textarea name="message" required maxlength="5000"></textarea></div>
<input type="text" name="website" style="display:none" tabindex="-1" autocomplete="off">
<button class="btn" type="submit">Kirim Pesan</button>
</form>
</div>
</div></div></section>"#,
        email = esc(setting(s, "owner_email", "")),
        phone = esc(setting(s, "owner_phone", "")),
        address = esc(setting(s, "owner_address", "")),
        wa_card = wa_card,
        flash = flash_html,
        subject = esc(subject),
        mail = icon("mail", 32),
        phone_ic = icon("phone", 32),
        pin = icon("map-pin", 32),
    );
    layout(s, "Kontak", "Hubungi saya", "contact", &body)
}

pub fn not_found(s: &Settings) -> String {
    let body = format!(
        r#"<section class="error-section"><div class="container">
<div class="error-code">404</div>
<h1>Halaman Tidak Ditemukan</h1>
<p>Halaman yang Anda cari tidak ada atau sudah dipindahkan.</p>
<a class="btn lg" href="/">Kembali ke Beranda</a>
</div></section>"#
    );
    layout(s, "404", "Halaman tidak ditemukan", "", &body)
}

pub fn maintenance(s: &Settings) -> String {
    let body = format!(
        r#"<section class="error-section"><div class="container">
<div style="color:var(--accent);margin-bottom:16px">{construction}</div>
<h1>Sedang Maintenance</h1>
<p>Website sedang dalam perawatan. Silakan kembali lagi nanti.</p>
</div></section>"#,
        construction = icon("construction", 72)
    );
    layout(s, "Maintenance", "Sedang maintenance", "", &body)
}

pub fn sitemap_xml(conn: &Connection, base: &str) -> String {
    let mut urls = vec![
        ("/".to_string(), "1.0"),
        ("/about".to_string(), "0.8"),
        ("/portfolio".to_string(), "0.9"),
        ("/blog".to_string(), "0.9"),
        ("/services".to_string(), "0.8"),
        ("/contact".to_string(), "0.7"),
    ];
    for r in query_rows(conn, "SELECT slug FROM projects WHERE is_active = 1", &[]) {
        urls.push((format!("/portfolio/{}", v_str(&r, "slug")), "0.7"));
    }
    for r in query_rows(conn, "SELECT slug FROM blogs WHERE status = 'published'", &[]) {
        urls.push((format!("/blog/{}", v_str(&r, "slug")), "0.7"));
    }
    let items = urls
        .iter()
        .map(|(u, p)| {
            format!(
                "<url><loc>{}{}</loc><priority>{}</priority></url>",
                esc(base),
                esc(u),
                p
            )
        })
        .collect::<Vec<_>>()
        .join("");
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">{}</urlset>",
        items
    )
}

pub fn feed_xml(conn: &Connection, s: &Settings, base: &str) -> String {
    let posts = query_rows(
        conn,
        "SELECT * FROM blogs WHERE status = 'published' ORDER BY published_at DESC LIMIT 20",
        &[],
    );
    let items = posts
        .iter()
        .map(|r| {
            format!(
                "<item><title>{}</title><link>{}/blog/{}</link><guid>{}/blog/{}</guid><pubDate>{}</pubDate><description>{}</description></item>",
                esc(&v_str(r, "title")),
                esc(base),
                esc(&v_str(r, "slug")),
                esc(base),
                esc(&v_str(r, "slug")),
                esc(&v_str(r, "published_at")),
                esc(&excerpt(&v_str(r, "excerpt"), 200))
            )
        })
        .collect::<Vec<_>>()
        .join("");
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<rss version=\"2.0\"><channel><title>{}</title><link>{}</link><description>{}</description>{}</channel></rss>",
        esc(setting(s, "site_name", "Blog")),
        esc(base),
        esc(setting(s, "site_description", "")),
        items
    )
}
