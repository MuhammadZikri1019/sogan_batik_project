mod auth;
mod live;
mod platform;
mod web;
mod worker;

use axum::{extract::FromRef, routing::{get, post}, Router};
use axum_inertia::{vite, InertiaConfig};
use sqlx::{postgres::PgPoolOptions, PgPool};
use std::env;

#[derive(Clone)]
pub struct App {
    pub db: PgPool,
    pub inertia: InertiaConfig,
}

impl FromRef<App> for InertiaConfig {
    fn from_ref(app: &App) -> InertiaConfig { app.inertia.clone() }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    let db = PgPoolOptions::new().connect(&env::var("DATABASE_URL")?).await?;
    sqlx::migrate!().run(&db).await?;
    auth::buat_admin(&db, &env::var("ADMIN_EMAIL")?, &env::var("ADMIN_SANDI")?).await?;

    // halaman React dilayani Vite di port 5173 selama pengembangan
    let inertia = vite::Development::default()
        .port(5173).main("src/main.jsx").lang("id").title("Sogan Batik").into_config();

    let rute = Router::new()
        .route("/", get(web::beranda))
        .route("/login", get(auth::form_login).post(auth::login))
        .route("/logout", post(auth::logout))
        .with_state(App { db, inertia });
    let l = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    println!("Buka http://localhost:3000");
    axum::serve(l, rute).await?;
    Ok(())
}
