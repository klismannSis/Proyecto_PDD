//! Backend del Banco de Sangre — enfoque PDD (Proof-Driven Development).
//!
//!   verified/   → reglas médicas DEMOSTRADAS con Verus
//!   src/tcb/    → frontera de confianza (respaldada con tests)
//!   src/api.rs  → rutas HTTP (T6)
//!
//! Ejecutar desde la raíz del proyecto:   cargo run -p backend

mod api;
mod semilla;
mod tcb;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use axum::routing::{get, post};
use axum::Router;
use tower_http::cors::CorsLayer;
use tower_http::services::{ServeDir, ServeFile};

/// Busca la raíz del proyecto (la carpeta que contiene `pdd/`).
fn encontrar_raiz() -> PathBuf {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    for c in cwd.ancestors() {
        if c.join("pdd").is_dir() && c.join("verified").is_dir() {
            return c.to_path_buf();
        }
    }
    cwd
}

#[tokio::main]
async fn main() {
    let raiz = encontrar_raiz();
    let ruta_db = std::env::var("DB_PATH").unwrap_or_else(|_| raiz.join("banco_sangre.db").to_string_lossy().into_owned());
    let conn = tcb::db::abrir(&ruta_db).expect("no se pudo abrir la base de datos SQLite");
    if tcb::db::contar_unidades(&conn).unwrap_or(0) == 0 {
        let n = semilla::sembrar(&conn).expect("no se pudo sembrar la base de datos");
        println!("  Base de datos nueva: {n} unidades de demostración cargadas.");
    }

    let estado = api::AppState { db: Arc::new(Mutex::new(conn)), raiz: raiz.clone() };

    let rutas_api = Router::new()
        .route("/api/salud", get(api::salud))
        .route("/api/unidades", get(api::listar_unidades).post(api::crear_unidad))
        .route("/api/transfusiones", get(api::listar_transfusiones).post(api::solicitar_transfusion))
        .route("/api/matriz", get(api::matriz))
        .route("/api/evaluar", post(api::evaluar))
        .route("/api/pdd", get(api::evidencia_pdd))
        .route("/api/demo/reiniciar", post(api::reiniciar_demo))
        .with_state(estado);

    // Si el frontend React ya fue compilado (npm run build), se sirve desde aquí.
    let dist = raiz.join("frontend").join("dist");
    let app = if dist.join("index.html").exists() {
        rutas_api.fallback_service(ServeDir::new(&dist).fallback(ServeFile::new(dist.join("index.html"))))
    } else {
        rutas_api
    }
    .layer(CorsLayer::permissive());

    let puerto = std::env::var("PORT").unwrap_or_else(|_| "3000".into());
    let addr = format!("127.0.0.1:{puerto}");
    let listener = tokio::net::TcpListener::bind(&addr).await.expect("puerto ocupado");
    println!("\n  Banco de Sangre PDD  →  http://{addr}");
    println!("  Base de datos: {ruta_db}");
    if dist.join("index.html").exists() {
        println!("  Frontend:      servido desde frontend/dist");
    } else {
        println!("  Frontend:      ejecute `npm run dev` en frontend/ (http://localhost:5173)");
    }
    axum::serve(listener, app).await.unwrap();
}
