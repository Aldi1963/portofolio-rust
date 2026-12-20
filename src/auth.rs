use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;
use rusqlite::{params, Connection};

use crate::db::{query_one, v_i64, v_str};
use crate::util::{now_unix, random_token};

pub fn hash_password(password: &str) -> String {
    let salt = SaltString::generate(&mut rand::rngs::OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .unwrap_or_default()
}

pub fn verify_password(password: &str, hash: &str) -> bool {
    match PasswordHash::new(hash) {
        Ok(parsed) => Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok(),
        Err(_) => false,
    }
}

pub struct Session {
    pub user_id: i64,
    pub username: String,
    pub csrf: String,
}

const SESSION_TTL: i64 = 7 * 24 * 3600;

/// Buat sesi baru, kembalikan (token, csrf).
pub fn create_session(conn: &Connection, user_id: i64) -> (String, String) {
    let token = random_token(48);
    let csrf = random_token(32);
    conn.execute(
        "INSERT INTO sessions (token, user_id, csrf, expires_at) VALUES (?1, ?2, ?3, ?4)",
        params![token, user_id, csrf, now_unix() + SESSION_TTL],
    )
    .ok();
    (token, csrf)
}

pub fn get_session(conn: &Connection, token: &str) -> Option<Session> {
    let row = query_one(
        conn,
        "SELECT s.user_id AS user_id, s.csrf AS csrf, u.username AS username \
         FROM sessions s JOIN users u ON u.id = s.user_id \
         WHERE s.token = ?1 AND s.expires_at > ?2",
        &[&token, &now_unix()],
    )?;
    Some(Session {
        user_id: v_i64(&row, "user_id"),
        username: v_str(&row, "username"),
        csrf: v_str(&row, "csrf"),
    })
}

pub fn delete_session(conn: &Connection, token: &str) {
    conn.execute("DELETE FROM sessions WHERE token = ?1", params![token])
        .ok();
}

pub fn session_cookie(token: &str) -> String {
    format!(
        "session={}; HttpOnly; Path=/; SameSite=Lax; Max-Age={}",
        token, SESSION_TTL
    )
}

pub fn clear_cookie() -> String {
    "session=; HttpOnly; Path=/; SameSite=Lax; Max-Age=0".to_string()
}
