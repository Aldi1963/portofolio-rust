mod admin;
mod auth;
mod db;
mod icons;
mod style;
mod tech_icons;
mod util;
mod views;

use std::collections::HashMap;
use std::io::Read;
use std::sync::Arc;

use rusqlite::params;
use tiny_http::{Header, Method, Request, Response, Server};

use db::Db;
use util::{cookie_value, parse_form, split_url};

struct Resp {
    status: u16,
    content_type: String,
    body: Vec<u8>,
    headers: Vec<(String, String)>,
}

impl Resp {
    fn html(body: String) -> Resp {
        Resp {
            status: 200,
            content_type: "text/html; charset=utf-8".to_string(),
            body: body.into_bytes(),
            headers: Vec::new(),
        }
    }
    fn status_html(status: u16, body: String) -> Resp {
        Resp { status, ..Resp::html(body) }
    }
    fn text(body: &str, content_type: &str) -> Resp {
        Resp {
            status: 200,
            content_type: content_type.to_string(),
            body: body.as_bytes().to_vec(),
            headers: Vec::new(),
        }
    }
    fn redirect(location: &str) -> Resp {
        Resp {
            status: 303,
            content_type: "text/html; charset=utf-8".to_string(),
            body: Vec::new(),
            headers: vec![("Location".to_string(), location.to_string())],
        }
    }
    fn with_header(mut self, key: &str, value: String) -> Resp {
        self.headers.push((key.to_string(), value));
        self
    }
}

struct Ctx {
    method: Method,
    path: String,
    query: HashMap<String, String>,
    form: HashMap<String, String>,
    cookie: String,
    user_agent: String,
    ip: String,
    host: String,
    proto: String,
}

impl Ctx {
    fn base_url(&self) -> String {
        let scheme = if self.proto == "https" { "https" } else { "http" };
        format!("{}://{}", scheme, self.host)
    }
}

fn header_value(req: &Request, name: &str) -> String {
    req.headers()
        .iter()
        .find(|h| h.field.to_string().eq_ignore_ascii_case(name))
        .map(|h| h.value.as_str().to_string())
        .unwrap_or_default()
}

fn main() {
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8080);
    let db_path = std::env::var("DATABASE_PATH").unwrap_or_else(|_| "portfolio.db".to_string());
    let db = Arc::new(db::open(&db_path));

    let addr = format!("0.0.0.0:{}", port);
    let server = Arc::new(Server::http(&addr).unwrap_or_else(|e| {
        panic!("gagal listen di {}: {:?}", addr, e);
    }));
    println!("🦀 Portofolio Rust jalan di http://{} (database: {})", addr, db_path);
    println!("   Admin: http://localhost:{}/admin/login", port);

    let threads = 8;
    let mut handles = Vec::new();
    for _ in 0..threads {
        let server = Arc::clone(&server);
        let db = Arc::clone(&db);
        handles.push(std::thread::spawn(move || loop {
            match server.recv() {
                Ok(req) => handle(&db, req),
                Err(_) => break,
            }
        }));
    }
    for h in handles {
        let _ = h.join();
    }
}

fn handle(db: &Db, mut req: Request) {
    let method = req.method().clone();
    let (path, query) = split_url(req.url());
    let cookie = header_value(&req, "Cookie");
    let user_agent = header_value(&req, "User-Agent");
    let host = header_value(&req, "Host");
    let proto = header_value(&req, "X-Forwarded-Proto");
    let ip = req
        .remote_addr()
        .map(|a| a.ip().to_string())
        .unwrap_or_default();

    let mut form = HashMap::new();
    if method == Method::Post {
        let mut body = String::new();
        let _ = req
            .as_reader()
            .take(1_000_000)
            .read_to_string(&mut body);
        form = parse_form(&body);
    }

    let ctx = Ctx {
        method,
        path,
        query,
        form,
        cookie,
        user_agent,
        ip,
        host,
        proto,
    };

    let resp = route(db, &ctx);

    let mut response = Response::from_data(resp.body)
        .with_status_code(resp.status)
        .with_header(
            Header::from_bytes(&b"Content-Type"[..], resp.content_type.as_bytes()).unwrap(),
        )
        .with_header(
            Header::from_bytes(&b"X-Content-Type-Options"[..], &b"nosniff"[..]).unwrap(),
        )
        .with_header(
            Header::from_bytes(&b"X-Frame-Options"[..], &b"SAMEORIGIN"[..]).unwrap(),
        )
        .with_header(
            Header::from_bytes(&b"Referrer-Policy"[..], &b"strict-origin-when-cross-origin"[..])
                .unwrap(),
        );
    for (k, v) in resp.headers {
        if let Ok(h) = Header::from_bytes(k.as_bytes(), v.as_bytes()) {
            response.add_header(h);
        }
    }
    let _ = req.respond(response);
}

fn route(db: &Db, ctx: &Ctx) -> Resp {
    let conn = db.0.lock().unwrap();
    let settings = db::get_settings(&conn);
    let path = ctx.path.as_str();
    let is_post = ctx.method == Method::Post;

    // aset statis
    if !is_post {
        match path {
            "/assets/style.css" => {
                return Resp::text(style::CSS, "text/css; charset=utf-8")
                    .with_header("Cache-Control", "public, max-age=86400".to_string());
            }
            "/favicon.svg" | "/favicon.ico" => {
                return Resp::text(style::FAVICON_SVG, "image/svg+xml")
                    .with_header("Cache-Control", "public, max-age=86400".to_string());
            }
            "/robots.txt" => {
                return Resp::text(
                    &format!(
                        "User-agent: *\nAllow: /\nDisallow: /admin\nSitemap: {}/sitemap.xml\n",
                        ctx.base_url()
                    ),
                    "text/plain; charset=utf-8",
                );
            }
            "/sitemap.xml" => {
                return Resp::text(
                    &views::sitemap_xml(&conn, &ctx.base_url()),
                    "application/xml; charset=utf-8",
                );
            }
            "/feed.xml" => {
                return Resp::text(
                    &views::feed_xml(&conn, &settings, &ctx.base_url()),
                    "application/rss+xml; charset=utf-8",
                );
            }
            _ => {}
        }
        if let Some(name) = path.strip_prefix("/uploads/") {
            return serve_upload(name);
        }
    }

    // admin
    if path == "/admin" || path.starts_with("/admin/") {
        return admin_route(&conn, &settings, ctx);
    }

    // maintenance mode
    if settings.get("maintenance_mode").map(|v| v == "1").unwrap_or(false) {
        return Resp::status_html(503, views::maintenance(&settings));
    }

    // catat pengunjung untuk halaman publik
    if !is_post {
        conn.execute(
            "INSERT INTO visitors (ip_address, user_agent, page_visited) VALUES (?1, ?2, ?3)",
            params![ctx.ip, ctx.user_agent, path],
        )
        .ok();
    }

    match (is_post, path) {
        (false, "/") => Resp::html(views::home(&conn, &settings)),
        (false, "/about") => Resp::html(views::about(&conn, &settings)),
        (false, "/portfolio") => Resp::html(views::portfolio_list(
            &conn,
            &settings,
            ctx.query.get("kategori").map(|s| s.as_str()).unwrap_or(""),
        )),
        (false, "/blog") => Resp::html(views::blog_list(
            &conn,
            &settings,
            ctx.query.get("kategori").map(|s| s.as_str()).unwrap_or(""),
            ctx.query.get("q").map(|s| s.as_str()).unwrap_or(""),
        )),
        (false, "/services") => Resp::html(views::services_page(&conn, &settings)),
        (false, "/contact") => {
            let flash = if ctx.query.contains_key("ok") {
                "Pesan terkirim! Terima kasih, saya akan membalas secepatnya.".to_string()
            } else if let Some(e) = ctx.query.get("err") {
                format!("ERR:{}", e)
            } else {
                String::new()
            };
            Resp::html(views::contact_page(
                &settings,
                &flash,
                ctx.query.get("subjek").map(|s| s.as_str()).unwrap_or(""),
            ))
        }
        (true, "/contact") => contact_submit(&conn, ctx),
        (true, "/newsletter") => newsletter_submit(&conn, &settings, ctx),
        _ => {
            if !is_post {
                if let Some(slug) = path.strip_prefix("/portfolio/") {
                    if !slug.is_empty() && !slug.contains('/') {
                        if let Some(page) = views::portfolio_detail(&conn, &settings, slug, &ctx.base_url()) {
                            return Resp::html(page);
                        }
                    }
                }
                if let Some(slug) = path.strip_prefix("/blog/") {
                    if !slug.is_empty() && !slug.contains('/') {
                        let flash = if ctx.query.contains_key("ok") {
                            "Komentar terkirim dan menunggu persetujuan admin. Terima kasih!"
                        } else {
                            ""
                        };
                        if let Some(page) = views::blog_detail(&conn, &settings, slug, flash) {
                            return Resp::html(page);
                        }
                    }
                }
            }
            if is_post {
                if let Some(rest) = path.strip_prefix("/blog/") {
                    if let Some(slug) = rest.strip_suffix("/comment") {
                        return comment_submit(&conn, ctx, slug);
                    }
                }
            }
            Resp::status_html(404, views::not_found(&settings))
        }
    }
}

fn serve_upload(name: &str) -> Resp {
    if name.is_empty() || name.contains("..") || name.contains('/') || name.contains('\\') {
        return Resp::status_html(404, "Tidak ditemukan".to_string());
    }
    let path = std::path::Path::new("uploads").join(name);
    match std::fs::read(&path) {
        Ok(bytes) => {
            let ct = match name.rsplit('.').next().unwrap_or("").to_ascii_lowercase().as_str() {
                "png" => "image/png",
                "jpg" | "jpeg" => "image/jpeg",
                "gif" => "image/gif",
                "webp" => "image/webp",
                "svg" => "image/svg+xml",
                "pdf" => "application/pdf",
                _ => "application/octet-stream",
            };
            Resp {
                status: 200,
                content_type: ct.to_string(),
                body: bytes,
                headers: vec![("Cache-Control".to_string(), "public, max-age=86400".to_string())],
            }
        }
        Err(_) => Resp::status_html(404, "Tidak ditemukan".to_string()),
    }
}

fn honeypot_filled(ctx: &Ctx) -> bool {
    ctx.form
        .get("website")
        .map(|v| !v.trim().is_empty())
        .unwrap_or(false)
}

fn contact_submit(conn: &rusqlite::Connection, ctx: &Ctx) -> Resp {
    if honeypot_filled(ctx) {
        return Resp::redirect("/contact?ok=1");
    }
    let get = |k: &str| ctx.form.get(k).map(|s| s.trim().to_string()).unwrap_or_default();
    let (name, email, phone, subject, message) = (
        get("name"),
        get("email"),
        get("phone"),
        get("subject"),
        get("message"),
    );
    if name.is_empty() || subject.is_empty() || message.is_empty() || !util::valid_email(&email) {
        return Resp::redirect(
            "/contact?err=Mohon+isi+nama%2C+email+valid%2C+subjek%2C+dan+pesan.",
        );
    }
    conn.execute(
        "INSERT INTO contacts (name, email, phone, subject, message) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![name, email, phone, subject, message],
    )
    .ok();
    Resp::redirect("/contact?ok=1")
}

fn comment_submit(conn: &rusqlite::Connection, ctx: &Ctx, slug: &str) -> Resp {
    let back = format!("/blog/{}?ok=1", slug);
    if honeypot_filled(ctx) {
        return Resp::redirect(&back);
    }
    let get = |k: &str| ctx.form.get(k).map(|s| s.trim().to_string()).unwrap_or_default();
    let (name, email, content) = (get("name"), get("email"), get("content"));
    if name.is_empty() || content.is_empty() || !util::valid_email(&email) {
        return Resp::redirect(&format!("/blog/{}", slug));
    }
    if let Some(blog) = db::query_one(conn, "SELECT id FROM blogs WHERE slug = ?1", &[&slug]) {
        conn.execute(
            "INSERT INTO comments (blog_id, name, email, content) VALUES (?1, ?2, ?3, ?4)",
            params![db::v_i64(&blog, "id"), name, email, content],
        )
        .ok();
    }
    Resp::redirect(&back)
}

fn newsletter_submit(
    conn: &rusqlite::Connection,
    settings: &views::Settings,
    ctx: &Ctx,
) -> Resp {
    let email = ctx
        .form
        .get("email")
        .map(|s| s.trim().to_string())
        .unwrap_or_default();
    let msg = if util::valid_email(&email) {
        conn.execute(
            "INSERT OR IGNORE INTO newsletter (email) VALUES (?1)",
            params![email],
        )
        .ok();
        "Terima kasih sudah berlangganan newsletter!"
    } else {
        "Alamat email tidak valid."
    };
    let body = format!(
        "<section class=\"block\"><div class=\"container center\"><h1 style=\"margin-bottom:16px\">Newsletter</h1><p style=\"color:var(--muted);margin-bottom:26px\">{}</p><a class=\"btn\" href=\"/\">Kembali ke Beranda</a></div></section>",
        util::esc(msg)
    );
    Resp::html(views::layout(settings, "Newsletter", "", "", &body))
}

// ---------------- admin ----------------

fn admin_route(conn: &rusqlite::Connection, settings: &views::Settings, ctx: &Ctx) -> Resp {
    let path = ctx.path.as_str();
    let is_post = ctx.method == Method::Post;

    if path == "/admin/login" {
        if is_post {
            return login_submit(conn, settings, ctx);
        }
        return Resp::html(admin::login_page(settings, ""));
    }

    // wajib login
    let token = cookie_value(&ctx.cookie, "session").unwrap_or_default();
    let session = match auth::get_session(conn, &token) {
        Some(s) => s,
        None => return Resp::redirect("/admin/login"),
    };

    // CSRF untuk semua POST admin
    if is_post {
        let csrf = ctx.form.get("csrf").map(|s| s.as_str()).unwrap_or("");
        if csrf != session.csrf {
            return Resp::status_html(403, "Token CSRF tidak valid. <a href=\"/admin\">Kembali</a>".to_string());
        }
    }

    match (is_post, path) {
        (false, "/admin") => Resp::html(admin::dashboard(conn, settings, &session)),
        (true, "/admin/logout") => {
            auth::delete_session(conn, &token);
            Resp::redirect("/admin/login").with_header("Set-Cookie", auth::clear_cookie())
        }
        (false, "/admin/messages") => Resp::html(admin::messages_list(conn, settings, &session)),
        (false, "/admin/comments") => Resp::html(admin::comments_list(conn, settings, &session)),
        (false, "/admin/settings") => {
            let flash = if ctx.query.contains_key("ok") {
                "Pengaturan tersimpan."
            } else {
                ""
            };
            Resp::html(admin::settings_page(settings, &session, flash))
        }
        (true, "/admin/settings") => {
            admin::settings_save(conn, &ctx.form);
            Resp::redirect("/admin/settings?ok=1")
        }
        (false, "/admin/change-password") => {
            let flash = if ctx.query.contains_key("ok") {
                "Password berhasil diganti."
            } else {
                ""
            };
            Resp::html(admin::change_password_page(settings, &session, flash, ""))
        }
        (true, "/admin/change-password") => {
            change_password_submit(conn, settings, &session, ctx)
        }
        _ => admin_crud(conn, settings, &session, ctx),
    }
}

fn login_submit(conn: &rusqlite::Connection, settings: &views::Settings, ctx: &Ctx) -> Resp {
    let username = ctx.form.get("username").map(|s| s.trim().to_string()).unwrap_or_default();
    let password = ctx.form.get("password").cloned().unwrap_or_default();
    let user = db::query_one(
        conn,
        "SELECT * FROM users WHERE username = ?1",
        &[&username],
    );
    let user = match user {
        Some(u) => u,
        None => {
            return Resp::html(admin::login_page(settings, "Username atau password salah."));
        }
    };
    let locked_until = db::v_str(&user, "locked_until");
    if !locked_until.is_empty() && locked_until > util::now_str() {
        return Resp::html(admin::login_page(
            settings,
            "Akun terkunci sementara karena terlalu banyak percobaan. Coba lagi nanti.",
        ));
    }
    if !auth::verify_password(&password, &db::v_str(&user, "password")) {
        let attempts = db::v_i64(&user, "login_attempts") + 1;
        if attempts >= 5 {
            conn.execute(
                "UPDATE users SET login_attempts = 0, locked_until = ?1 WHERE id = ?2",
                params![util::fmt_ts(util::now_unix() + 900), db::v_i64(&user, "id")],
            )
            .ok();
            return Resp::html(admin::login_page(
                settings,
                "Terlalu banyak percobaan gagal. Akun dikunci 15 menit.",
            ));
        }
        conn.execute(
            "UPDATE users SET login_attempts = ?1 WHERE id = ?2",
            params![attempts, db::v_i64(&user, "id")],
        )
        .ok();
        return Resp::html(admin::login_page(settings, "Username atau password salah."));
    }
    conn.execute(
        "UPDATE users SET login_attempts = 0, locked_until = NULL, last_login = datetime('now') WHERE id = ?1",
        params![db::v_i64(&user, "id")],
    )
    .ok();
    let (token, _csrf) = auth::create_session(conn, db::v_i64(&user, "id"));
    Resp::redirect("/admin").with_header("Set-Cookie", auth::session_cookie(&token))
}

fn change_password_submit(
    conn: &rusqlite::Connection,
    settings: &views::Settings,
    session: &auth::Session,
    ctx: &Ctx,
) -> Resp {
    let old = ctx.form.get("old_password").cloned().unwrap_or_default();
    let new = ctx.form.get("new_password").cloned().unwrap_or_default();
    let confirm = ctx.form.get("confirm_password").cloned().unwrap_or_default();
    let user = db::query_one(conn, "SELECT * FROM users WHERE id = ?1", &[&session.user_id]);
    let err = |msg: &str| {
        Resp::html(admin::change_password_page(settings, session, "", msg))
    };
    match user {
        Some(u) if auth::verify_password(&old, &db::v_str(&u, "password")) => {}
        _ => return err("Password lama salah."),
    }
    if new.len() < 8 {
        return err("Password baru minimal 8 karakter.");
    }
    if new != confirm {
        return err("Konfirmasi password tidak sama.");
    }
    conn.execute(
        "UPDATE users SET password = ?1 WHERE id = ?2",
        params![auth::hash_password(&new), session.user_id],
    )
    .ok();
    Resp::redirect("/admin/change-password?ok=1")
}

fn admin_crud(
    conn: &rusqlite::Connection,
    settings: &views::Settings,
    session: &auth::Session,
    ctx: &Ctx,
) -> Resp {
    let path = ctx.path.as_str();
    let is_post = ctx.method == Method::Post;
    let parts: Vec<&str> = path.trim_matches('/').split('/').collect();
    // ["admin", key, ...]
    if parts.len() < 2 {
        return Resp::redirect("/admin");
    }
    let key = parts[1];

    // pesan & komentar punya handler sendiri
    if key == "messages" && parts.len() >= 3 {
        if let Ok(id) = parts[2].parse::<i64>() {
            match (is_post, parts.get(3).copied()) {
                (false, None) => {
                    if let Some(page) = admin::message_view(conn, settings, session, id) {
                        return Resp::html(page);
                    }
                }
                (true, Some("delete")) => {
                    conn.execute("DELETE FROM contacts WHERE id = ?1", params![id]).ok();
                    return Resp::redirect("/admin/messages");
                }
                (true, Some("replied")) => {
                    conn.execute(
                        "UPDATE contacts SET is_replied = 1 - is_replied WHERE id = ?1",
                        params![id],
                    )
                    .ok();
                    return Resp::redirect(&format!("/admin/messages/{}", id));
                }
                _ => {}
            }
        }
        return Resp::redirect("/admin/messages");
    }
    if key == "comments" && parts.len() >= 4 && is_post {
        if let Ok(id) = parts[2].parse::<i64>() {
            match parts[3] {
                "approve" => {
                    conn.execute(
                        "UPDATE comments SET is_approved = 1 WHERE id = ?1",
                        params![id],
                    )
                    .ok();
                }
                "delete" => {
                    conn.execute("DELETE FROM comments WHERE id = ?1", params![id]).ok();
                }
                _ => {}
            }
        }
        return Resp::redirect("/admin/comments");
    }

    let entity = match admin::find_entity(key) {
        Some(e) => e,
        None => return Resp::status_html(404, views::not_found(settings)),
    };

    match (is_post, parts.len(), parts.get(2).copied()) {
        (false, 2, _) => {
            let flash = if ctx.query.contains_key("ok") {
                "Data tersimpan."
            } else {
                ""
            };
            Resp::html(admin::entity_list(conn, settings, session, &entity, flash))
        }
        (false, 3, Some("new")) => {
            Resp::html(admin::entity_form(conn, settings, session, &entity, None, ""))
        }
        (true, 3, Some("new")) => match admin::entity_save(conn, &entity, None, &ctx.form) {
            Ok(()) => Resp::redirect(&format!("/admin/{}?ok=1", key)),
            Err(msg) => Resp::html(admin::entity_form(conn, settings, session, &entity, None, &msg)),
        },
        (false, 4, Some(id_str)) if parts[3] == "edit" => match id_str.parse::<i64>() {
            Ok(id) => Resp::html(admin::entity_form(conn, settings, session, &entity, Some(id), "")),
            Err(_) => Resp::redirect(&format!("/admin/{}", key)),
        },
        (true, 4, Some(id_str)) if parts[3] == "edit" => match id_str.parse::<i64>() {
            Ok(id) => match admin::entity_save(conn, &entity, Some(id), &ctx.form) {
                Ok(()) => Resp::redirect(&format!("/admin/{}?ok=1", key)),
                Err(msg) => {
                    Resp::html(admin::entity_form(conn, settings, session, &entity, Some(id), &msg))
                }
            },
            Err(_) => Resp::redirect(&format!("/admin/{}", key)),
        },
        (true, 4, Some(id_str)) if parts[3] == "delete" => {
            if let Ok(id) = id_str.parse::<i64>() {
                admin::entity_delete(conn, &entity, id);
            }
            Resp::redirect(&format!("/admin/{}?ok=1", key))
        }
        _ => Resp::redirect("/admin"),
    }
}
