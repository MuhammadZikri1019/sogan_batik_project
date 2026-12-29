use crate::{auth, App};
use axum_inertia::Inertia;
use serde_json::json;
use axum::{extract::State, http::{HeaderMap, StatusCode}, response::{IntoResponse, Response}};

pub struct Galat(String);
impl<E: std::error::Error> From<E> for Galat {
    fn from(e: E) -> Self { Galat(e.to_string()) }
}
impl IntoResponse for Galat {
    fn into_response(self) -> Response {
        eprintln!("{}", self.0);
        (StatusCode::INTERNAL_SERVER_ERROR, "Terjadi kesalahan, cek terminal.").into_response()
    }
}
pub type Hasil = Result<Response, Galat>;

pub async fn beranda(State(app): State<App>, i: Inertia, h: HeaderMap) -> Hasil {
    let u = match auth::masuk(&app, &h, &["pemilik", "staf", "host"]).await { Ok(u) => u, Err(r) => return Ok(r) };
    let (terjadwal, terbit, gagal): (i64, i64, i64) = sqlx::query_as(
        "SELECT count(*) FILTER (WHERE status = 'dijadwalkan'), count(*) FILTER (WHERE status = 'terbit'),
                count(*) FILTER (WHERE status = 'gagal') FROM tugas_kirim")
        .fetch_one(&app.db).await?;
    Ok(i.render("Beranda", json!({
        "nama": u.nama, "peran": u.peran, "terjadwal": terjadwal, "terbit": terbit, "gagal": gagal
    })).into_response())
}
