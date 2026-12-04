//! T4 — Lectura del inventario y T5 — Registro atómico de la transfusión (piezas CONFIADAS).
//!
//! La prueba formal dice: "dado ESTE inventario, la unidad elegida es segura".
//! Que el inventario que se le pasa sea el real (solo unidades disponibles) y que
//! la unidad elegida se marque como usada una sola vez es responsabilidad de SQLite
//! y de este módulo. Por eso vive en la frontera de confianza y tiene tests.

use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct UnidadDb {
    pub id: i64,
    pub codigo: String,
    pub grupo: String,
    pub vence: String,
    pub volumen_ml: i64,
    pub donante: String,
    pub estado: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct TransfusionDb {
    pub id: i64,
    pub paciente: String,
    pub grupo_paciente: String,
    pub unidad_id: i64,
    pub codigo_unidad: String,
    pub grupo_unidad: String,
    pub fecha: String,
}

pub fn abrir(ruta: &str) -> rusqlite::Result<Connection> {
    let c = Connection::open(ruta)?;
    crear_esquema(&c)?;
    Ok(c)
}

#[cfg(test)]
pub fn abrir_en_memoria() -> rusqlite::Result<Connection> {
    let c = Connection::open_in_memory()?;
    crear_esquema(&c)?;
    Ok(c)
}

fn crear_esquema(c: &Connection) -> rusqlite::Result<()> {
    c.execute_batch(
        "PRAGMA foreign_keys = ON;
         CREATE TABLE IF NOT EXISTS unidades (
             id          INTEGER PRIMARY KEY AUTOINCREMENT,
             codigo      TEXT NOT NULL UNIQUE,
             grupo       TEXT NOT NULL,
             vence       TEXT NOT NULL,
             volumen_ml  INTEGER NOT NULL DEFAULT 450,
             donante     TEXT NOT NULL DEFAULT '',
             estado      TEXT NOT NULL DEFAULT 'disponible'
                         CHECK (estado IN ('disponible', 'transfundida'))
         );
         CREATE TABLE IF NOT EXISTS transfusiones (
             id              INTEGER PRIMARY KEY AUTOINCREMENT,
             paciente        TEXT NOT NULL,
             grupo_paciente  TEXT NOT NULL,
             unidad_id       INTEGER NOT NULL UNIQUE REFERENCES unidades(id),
             fecha           TEXT NOT NULL
         );",
    )
}

fn fila_unidad(r: &rusqlite::Row) -> rusqlite::Result<UnidadDb> {
    Ok(UnidadDb {
        id: r.get(0)?,
        codigo: r.get(1)?,
        grupo: r.get(2)?,
        vence: r.get(3)?,
        volumen_ml: r.get(4)?,
        donante: r.get(5)?,
        estado: r.get(6)?,
    })
}

const COLS: &str = "id, codigo, grupo, vence, volumen_ml, donante, estado";

pub fn contar_unidades(c: &Connection) -> rusqlite::Result<i64> {
    c.query_row("SELECT COUNT(*) FROM unidades", [], |r| r.get(0))
}

pub fn insertar_unidad(c: &Connection, grupo: &str, vence: &str, volumen_ml: i64, donante: &str) -> rusqlite::Result<UnidadDb> {
    let siguiente: i64 = c.query_row("SELECT COALESCE(MAX(id), 0) + 1 FROM unidades", [], |r| r.get(0))?;
    let codigo = format!("BS-{:05}", siguiente);
    c.execute(
        "INSERT INTO unidades (codigo, grupo, vence, volumen_ml, donante) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![codigo, grupo, vence, volumen_ml, donante],
    )?;
    let id = c.last_insert_rowid();
    c.query_row(&format!("SELECT {COLS} FROM unidades WHERE id = ?1"), [id], fila_unidad)
}

pub fn todas_las_unidades(c: &Connection) -> rusqlite::Result<Vec<UnidadDb>> {
    let mut st = c.prepare(&format!("SELECT {COLS} FROM unidades ORDER BY vence, id"))?;
    let filas = st.query_map([], fila_unidad)?;
    filas.collect()
}

/// T4: SOLO las unidades disponibles (nunca una ya transfundida).
pub fn unidades_disponibles(c: &Connection) -> rusqlite::Result<Vec<UnidadDb>> {
    let mut st = c.prepare(&format!("SELECT {COLS} FROM unidades WHERE estado = 'disponible' ORDER BY id"))?;
    let filas = st.query_map([], fila_unidad)?;
    filas.collect()
}

/// T5: marca la unidad como transfundida y registra la transfusión, todo o nada.
/// Falla si la unidad ya no estaba disponible (evita usar dos veces la misma bolsa).
pub fn registrar_transfusion(c: &mut Connection, unidad_id: i64, paciente: &str, grupo_paciente: &str, fecha: &str) -> Result<TransfusionDb, String> {
    let tx = c.transaction().map_err(|e| e.to_string())?;
    let cambiadas = tx
        .execute("UPDATE unidades SET estado = 'transfundida' WHERE id = ?1 AND estado = 'disponible'", [unidad_id])
        .map_err(|e| e.to_string())?;
    if cambiadas != 1 {
        return Err("La unidad ya no está disponible".into());
    }
    tx.execute(
        "INSERT INTO transfusiones (paciente, grupo_paciente, unidad_id, fecha) VALUES (?1, ?2, ?3, ?4)",
        params![paciente, grupo_paciente, unidad_id, fecha],
    )
    .map_err(|e| e.to_string())?;
    let id = tx.last_insert_rowid();
    tx.commit().map_err(|e| e.to_string())?;
    obtener_transfusion(c, id).map_err(|e| e.to_string())?.ok_or_else(|| "No se encontró la transfusión".into())
}

fn obtener_transfusion(c: &Connection, id: i64) -> rusqlite::Result<Option<TransfusionDb>> {
    c.query_row(
        "SELECT t.id, t.paciente, t.grupo_paciente, t.unidad_id, u.codigo, u.grupo, t.fecha
         FROM transfusiones t JOIN unidades u ON u.id = t.unidad_id WHERE t.id = ?1",
        [id],
        fila_transfusion,
    )
    .optional()
}

fn fila_transfusion(r: &rusqlite::Row) -> rusqlite::Result<TransfusionDb> {
    Ok(TransfusionDb {
        id: r.get(0)?,
        paciente: r.get(1)?,
        grupo_paciente: r.get(2)?,
        unidad_id: r.get(3)?,
        codigo_unidad: r.get(4)?,
        grupo_unidad: r.get(5)?,
        fecha: r.get(6)?,
    })
}

pub fn historial(c: &Connection) -> rusqlite::Result<Vec<TransfusionDb>> {
    let mut st = c.prepare(
        "SELECT t.id, t.paciente, t.grupo_paciente, t.unidad_id, u.codigo, u.grupo, t.fecha
         FROM transfusiones t JOIN unidades u ON u.id = t.unidad_id ORDER BY t.id DESC",
    )?;
    let filas = st.query_map([], fila_transfusion)?;
    filas.collect()
}

pub fn vaciar(c: &Connection) -> rusqlite::Result<()> {
    c.execute_batch("DELETE FROM transfusiones; DELETE FROM unidades; DELETE FROM sqlite_sequence;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn t4_disponibles_excluye_las_transfundidas() {
        let mut c = abrir_en_memoria().unwrap();
        let a = insertar_unidad(&c, "O-", "2027-01-01", 450, "").unwrap();
        let b = insertar_unidad(&c, "A+", "2027-01-01", 450, "").unwrap();
        registrar_transfusion(&mut c, a.id, "Paciente X", "A+", "2026-12-03").unwrap();
        let disp = unidades_disponibles(&c).unwrap();
        assert_eq!(disp.len(), 1);
        assert_eq!(disp[0].id, b.id);
    }

    #[test]
    fn t5_no_se_puede_usar_dos_veces_la_misma_unidad() {
        let mut c = abrir_en_memoria().unwrap();
        let a = insertar_unidad(&c, "O-", "2027-01-01", 450, "").unwrap();
        assert!(registrar_transfusion(&mut c, a.id, "P1", "O-", "2026-12-03").is_ok());
        assert!(registrar_transfusion(&mut c, a.id, "P2", "O-", "2026-12-03").is_err());
        assert_eq!(historial(&c).unwrap().len(), 1, "la segunda no dejó rastro (todo o nada)");
    }

    #[test]
    fn t4_ida_y_vuelta_de_datos() {
        let c = abrir_en_memoria().unwrap();
        let a = insertar_unidad(&c, "AB-", "2026-12-24", 300, "Donante 7").unwrap();
        let todas = todas_las_unidades(&c).unwrap();
        assert_eq!(todas.len(), 1);
        assert_eq!(todas[0].grupo, "AB-");
        assert_eq!(todas[0].vence, "2026-12-24");
        assert_eq!(todas[0].codigo, a.codigo);
        assert_eq!(todas[0].estado, "disponible");
    }
}
