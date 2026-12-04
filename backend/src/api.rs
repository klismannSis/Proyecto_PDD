//! Rutas HTTP. T6 — el handler que conecta las piezas confiadas con el núcleo verificado.
//!
//! Regla de oro del enfoque PDD: la DECISIÓN médica (¿esta unidad es segura? ¿cuál elijo?)
//! nunca se toma aquí. Este archivo solo traduce datos y llama a `verified::*`.

use std::sync::{Arc, Mutex};

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::tcb::{db, dominio, reloj};

#[derive(Clone)]
pub struct AppState {
    pub db: Arc<Mutex<Connection>>,
    pub raiz: std::path::PathBuf,
}

// ───────────────────────────── errores ─────────────────────────────
pub struct ApiError(StatusCode, String);

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.0, Json(json!({ "error": self.1 }))).into_response()
    }
}
fn malo(msg: impl Into<String>) -> ApiError {
    ApiError(StatusCode::BAD_REQUEST, msg.into())
}
fn interno(msg: impl ToString) -> ApiError {
    ApiError(StatusCode::INTERNAL_SERVER_ERROR, msg.to_string())
}
type R<T> = Result<Json<T>, ApiError>;

// ───────────────────────────── utilidades ─────────────────────────────

/// T6: convierte una fila de la BD en la `Unidad` del núcleo verificado.
fn a_unidad_verificada(u: &db::UnidadDb) -> Result<verified::Unidad, String> {
    let (abo, rh) = dominio::parse_grupo(&u.grupo)?;
    let vence = reloj::fecha_a_dia(reloj::parse_fecha(&u.vence)?)?;
    Ok(verified::Unidad { id: u.id as u64, abo, rh, vence })
}

#[derive(Serialize)]
struct Chequeo {
    abo: bool,
    rh: bool,
    vigente: bool,
    apta: bool,
}

/// Evalúa una unidad contra un receptor usando SOLO funciones verificadas.
fn chequear(u: verified::Unidad, abo: verified::GrupoAbo, rh: verified::FactorRh, hoy: u32) -> Chequeo {
    Chequeo {
        abo: verified::abo_compatible(u.abo, abo),
        rh: verified::rh_compatible(u.rh, rh),
        vigente: verified::vigente(u, hoy),
        apta: verified::puede_transfundir(u, abo, rh, hoy),
    }
}

// ───────────────────────────── handlers ─────────────────────────────

pub async fn salud() -> Json<Value> {
    Json(json!({ "estado": "ok", "hoy": reloj::hoy().to_string() }))
}

#[derive(Deserialize)]
pub struct ConsultaHoy {
    pub hoy: Option<String>,
}

pub async fn listar_unidades(State(s): State<AppState>, axum::extract::Query(q): axum::extract::Query<ConsultaHoy>) -> R<Value> {
    let hoy_f = reloj::hoy_o_simulada(q.hoy.as_deref()).map_err(malo)?;
    let hoy = reloj::fecha_a_dia(hoy_f).map_err(malo)?;
    let c = s.db.lock().unwrap();
    let todas = db::todas_las_unidades(&c).map_err(interno)?;
    let mut lista = Vec::new();
    for u in &todas {
        let v = a_unidad_verificada(u).map_err(interno)?;
        let dias = v.vence as i64 - hoy as i64;
        lista.push(json!({
            "id": u.id, "codigo": u.codigo, "grupo": u.grupo, "vence": u.vence,
            "volumen_ml": u.volumen_ml, "donante": u.donante, "estado": u.estado,
            "vigente": verified::vigente(v, hoy),
            "dias_restantes": dias,
        }));
    }
    Ok(Json(json!({ "hoy": hoy_f.to_string(), "unidades": lista })))
}

#[derive(Deserialize)]
pub struct NuevaUnidad {
    pub grupo: String,
    pub vence: String,
    pub volumen_ml: Option<i64>,
    pub donante: Option<String>,
}

pub async fn crear_unidad(State(s): State<AppState>, Json(n): Json<NuevaUnidad>) -> R<db::UnidadDb> {
    let (abo, rh) = dominio::parse_grupo(&n.grupo).map_err(malo)?;
    let vence = reloj::parse_fecha(&n.vence).map_err(malo)?;
    let vol = n.volumen_ml.unwrap_or(450);
    if !(100..=600).contains(&vol) {
        return Err(malo("El volumen debe estar entre 100 y 600 ml"));
    }
    let c = s.db.lock().unwrap();
    let u = db::insertar_unidad(&c, &dominio::grupo_a_texto(abo, rh), &vence.to_string(), vol, n.donante.as_deref().unwrap_or("").trim())
        .map_err(interno)?;
    Ok(Json(u))
}

#[derive(Deserialize)]
pub struct SolicitudTransfusion {
    pub paciente: String,
    pub grupo: String,
    pub hoy: Option<String>,
}

/// T6 — El corazón del sistema: el handler arma el inventario y
/// delega la elección a `verified::seleccionar_unidad` (demostrada por Verus).
pub async fn solicitar_transfusion(State(s): State<AppState>, Json(sol): Json<SolicitudTransfusion>) -> R<Value> {
    let paciente = sol.paciente.trim();
    if paciente.is_empty() {
        return Err(malo("Ingrese el nombre o código del paciente"));
    }
    let (abo, rh) = dominio::parse_grupo(&sol.grupo).map_err(malo)?;
    let hoy_f = reloj::hoy_o_simulada(sol.hoy.as_deref()).map_err(malo)?;
    let hoy = reloj::fecha_a_dia(hoy_f).map_err(malo)?;

    let mut c = s.db.lock().unwrap();
    // T4: inventario real (solo disponibles), en el MISMO orden que el vector verificado.
    let filas = db::unidades_disponibles(&c).map_err(interno)?;
    let mut inventario: Vec<verified::Unidad> = Vec::with_capacity(filas.len());
    for f in &filas {
        inventario.push(a_unidad_verificada(f).map_err(interno)?);
    }

    // ── DECISIÓN VERIFICADA ──────────────────────────────────────────
    let elegida = verified::seleccionar_unidad(&inventario, abo, rh, hoy);
    // ─────────────────────────────────────────────────────────────────

    let evaluacion: Vec<Value> = filas
        .iter()
        .zip(&inventario)
        .map(|(f, v)| {
            let ch = chequear(*v, abo, rh, hoy);
            json!({ "id": f.id, "codigo": f.codigo, "grupo": f.grupo, "vence": f.vence,
                    "chequeo": ch, "elegida": elegida.map(|i| filas[i].id == f.id).unwrap_or(false) })
        })
        .collect();

    match elegida {
        Some(i) => {
            let fila = &filas[i];
            let ch = chequear(inventario[i], abo, rh, hoy);
            // T5: registrar todo-o-nada
            let t = db::registrar_transfusion(&mut c, fila.id, paciente, &dominio::grupo_a_texto(abo, rh), &hoy_f.to_string())
                .map_err(|e| ApiError(StatusCode::CONFLICT, e))?;
            Ok(Json(json!({
                "asignada": true,
                "hoy": hoy_f.to_string(),
                "unidad": fila,
                "transfusion": t,
                "chequeo": ch,
                "garantia": "Verus demostró: la unidad elegida cumple transfusion_segura (ABO ∧ Rh ∧ vigencia) y es la apta que vence primero (FEFO).",
                "evaluacion": evaluacion,
            })))
        }
        None => Ok(Json(json!({
            "asignada": false,
            "hoy": hoy_f.to_string(),
            "motivo": format!("No hay unidades aptas para un paciente {}.", dominio::grupo_a_texto(abo, rh)),
            "garantia": "Verus demostró: si el resultado es 'ninguna', entonces NINGUNA unidad del inventario era segura para este paciente.",
            "evaluacion": evaluacion,
        }))),
    }
}

pub async fn listar_transfusiones(State(s): State<AppState>) -> R<Vec<db::TransfusionDb>> {
    let c = s.db.lock().unwrap();
    Ok(Json(db::historial(&c).map_err(interno)?))
}

/// Matriz 8×8 donante → receptor calculada con las funciones verificadas.
pub async fn matriz() -> Json<Value> {
    let grupos = dominio::TODOS_LOS_GRUPOS;
    let mut filas = Vec::new();
    for d in grupos {
        let (da, dr) = dominio::parse_grupo(d).unwrap();
        let celdas: Vec<bool> = grupos
            .iter()
            .map(|r| {
                let (ra, rr) = dominio::parse_grupo(r).unwrap();
                verified::abo_compatible(da, ra) && verified::rh_compatible(dr, rr)
            })
            .collect();
        filas.push(json!({ "donante": d, "receptores": celdas }));
    }
    Json(json!({ "grupos": grupos, "filas": filas }))
}

#[derive(Deserialize)]
pub struct Evaluar {
    pub donante: String,
    pub receptor: String,
    pub vence: String,
    pub hoy: Option<String>,
}

/// Simulador: evalúa un caso puntual con cada regla verificada por separado.
pub async fn evaluar(Json(e): Json<Evaluar>) -> R<Value> {
    let (da, dr) = dominio::parse_grupo(&e.donante).map_err(malo)?;
    let (ra, rr) = dominio::parse_grupo(&e.receptor).map_err(malo)?;
    let vence = reloj::fecha_a_dia(reloj::parse_fecha(&e.vence).map_err(malo)?).map_err(malo)?;
    let hoy_f = reloj::hoy_o_simulada(e.hoy.as_deref()).map_err(malo)?;
    let hoy = reloj::fecha_a_dia(hoy_f).map_err(malo)?;
    let u = verified::Unidad { id: 0, abo: da, rh: dr, vence };
    Ok(Json(json!({ "hoy": hoy_f.to_string(), "chequeo": chequear(u, ra, rr, hoy) })))
}

/// Evidencia PDD: trazabilidad requisito → prueba, y resultados de mutantes.
pub async fn evidencia_pdd(State(s): State<AppState>) -> R<Value> {
    let leer = |rel: &str| -> Value {
        std::fs::read_to_string(s.raiz.join(rel))
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or(Value::Null)
    };
    Ok(Json(json!({
        "trazabilidad": leer("pdd/trazabilidad.json"),
        "mutantes": leer("mutants/resultados.json"),
        "verificacion": leer("pdd/resultado_verus.json"),
    })))
}

pub async fn reiniciar_demo(State(s): State<AppState>) -> R<Value> {
    let c = s.db.lock().unwrap();
    db::vaciar(&c).map_err(interno)?;
    let n = crate::semilla::sembrar(&c).map_err(interno)?;
    Ok(Json(json!({ "ok": true, "unidades": n })))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn estado() -> AppState {
        let c = db::abrir_en_memoria().unwrap();
        crate::semilla::sembrar(&c).unwrap();
        AppState { db: Arc::new(Mutex::new(c)), raiz: ".".into() }
    }

    /// T6: el handler entrega la MISMA unidad que eligió el núcleo verificado,
    /// la registra y nunca la vuelve a ofrecer.
    #[tokio::test]
    async fn t6_handler_registra_la_unidad_elegida() {
        let s = estado();
        let pedir = |p: &str, g: &str| SolicitudTransfusion { paciente: p.into(), grupo: g.into(), hoy: None };
        let r1 = solicitar_transfusion(State(s.clone()), Json(pedir("P1", "O-"))).await.ok().unwrap().0;
        assert_eq!(r1["asignada"], true);
        assert_eq!(r1["unidad"]["grupo"], "O-");
        // La semilla tiene O- que vence en 3 días y en 20 días: FEFO elige la de 3 días.
        let id1 = r1["unidad"]["id"].clone();
        let r2 = solicitar_transfusion(State(s.clone()), Json(pedir("P2", "O-"))).await.ok().unwrap().0;
        assert_eq!(r2["asignada"], true);
        assert_ne!(r2["unidad"]["id"], id1, "no se reutiliza la misma bolsa");
        // Ya no quedan O- vigentes → ninguna
        let r3 = solicitar_transfusion(State(s.clone()), Json(pedir("P3", "O-"))).await.ok().unwrap().0;
        assert_eq!(r3["asignada"], false);
        let c = s.db.lock().unwrap();
        assert_eq!(db::historial(&c).unwrap().len(), 2);
    }

    #[tokio::test]
    async fn t6_rechaza_datos_invalidos() {
        let s = estado();
        let r = solicitar_transfusion(State(s), Json(SolicitudTransfusion { paciente: "P".into(), grupo: "Z+".into(), hoy: None })).await;
        assert!(r.is_err());
    }
}
