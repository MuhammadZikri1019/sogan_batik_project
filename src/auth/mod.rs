use crate::{web::{Galat, Hasil}, App};
use axum_inertia::Inertia;
use serde_json::json;
use axum::{extract::{Json, State}, http::{header, HeaderMap, StatusCode}, response::{IntoResponse, Redirect, Response}};
use sqlx::PgPool;
use std::collections::HashMap;

pub struct User { pub nama: String, pub peran: String }

pub async fn buat_admin(db: &PgPool, email: &str, sandi: &str) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO pengguna(nama, email, sandi_hash, peran)
                 VALUES('Admin', $1, crypt($2, gen_salt('bf')), 'admin') ON CONFLICT DO NOTHING")
        .bind(email).bind(sandi).execute(db).await?;
    Ok(())
}

fn token(h: &HeaderMap) -> &str {
    h.get(header::COOKIE).and_then(|v| v.to_str().ok())
        .and_then(|c| c.split("; ").find_map(|x| x.strip_prefix("sesi=")))
        .unwrap_or("")
}

// admin boleh membuka semua menu
pub async fn masuk(app: &App, h: &HeaderMap, boleh: &[&str]) -> Result<User, Response> {
    let data: Option<(String, String)> = sqlx::query_as(
        "SELECT p.nama, p.peran FROM sesi_login s JOIN pengguna p ON p.id = s.pengguna_id
         WHERE s.token = $1 AND s.habis > now() AND p.aktif")
        .bind(token(h)).fetch_optional(&app.db).await
        .map_err(|e| Galat::from(e).into_response())?;
    match data {
        None => Err(Redirect::to("/login").into_response()),
        Some((nama, peran)) if peran == "admin" || boleh.contains(&peran.as_str()) => Ok(User { nama, peran }),
        _ => Err((StatusCode::FORBIDDEN, "Peranmu tidak punya akses.").into_response()),
    }
}

fn halaman_login(i: Inertia, pesan: &str) -> Hasil {
    Ok(i.render("Login", json!({ "pesan": pesan })).into_response())
}

pub async fn form_login(i: Inertia) -> Hasil {
    halaman_login(i, "")
}

pub async fn login(State(app): State<App>, i: Inertia, Json(f): Json<HashMap<String, String>>) -> Hasil {
    let email = f.get("email").cloned().unwrap_or_default();
    let gagal: i64 = sqlx::query_scalar("SELECT count(*) FROM gagal_login WHERE email = $1 AND waktu > now() - interval '15 minutes'")
        .bind(&email).fetch_one(&app.db).await?;
    if gagal >= 5 {
        return halaman_login(i, "Terlalu banyak percobaan. Coba lagi 15 menit lagi.");
    }
    let baru: Option<String> = sqlx::query_scalar(
        "INSERT INTO sesi_login SELECT gen_random_uuid()::text, id, now() + interval '8 hours' FROM pengguna
         WHERE email = $1 AND sandi_hash = crypt($2, sandi_hash) AND aktif RETURNING token")
        .bind(&email).bind(f.get("sandi")).fetch_optional(&app.db).await?;
    let Some(t) = baru else {
        sqlx::query("INSERT INTO gagal_login(email) VALUES($1)").bind(&email).execute(&app.db).await?;
        return halaman_login(i, "Email atau sandi salah.");
    };
    sqlx::query("INSERT INTO log_aktivitas(pengguna_id, aksi) SELECT id, 'login' FROM pengguna WHERE email = $1")
        .bind(&email).execute(&app.db).await?;
    Ok(([(header::SET_COOKIE, format!("sesi={t}; HttpOnly; SameSite=Strict; Path=/"))], Redirect::to("/")).into_response())
}

pub async fn logout(State(app): State<App>, h: HeaderMap) -> Hasil {
    sqlx::query("DELETE FROM sesi_login WHERE token = $1").bind(token(&h)).execute(&app.db).await?;
    Ok(Redirect::to("/login").into_response())
}
