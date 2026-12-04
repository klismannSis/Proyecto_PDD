//! Datos de demostración (FICTICIOS). Las fechas se calculan desde hoy
//! para que siempre haya unidades vigentes, por vencer y vencidas.

use chrono::Duration;
use rusqlite::Connection;

use crate::tcb::{db, reloj};

pub fn sembrar(c: &Connection) -> rusqlite::Result<usize> {
    let hoy = reloj::hoy();
    // (grupo, días hasta el vencimiento, volumen, donante)
    let datos: [(&str, i64, i64, &str); 14] = [
        ("O-", 20, 450, "Donante 001"),
        ("O-", 3, 450, "Donante 002"),
        ("O+", 25, 450, "Donante 003"),
        ("O+", 9, 450, "Donante 004"),
        ("A+", 30, 450, "Donante 005"),
        ("A+", 6, 450, "Donante 006"),
        ("A-", 14, 450, "Donante 007"),
        ("B+", 18, 450, "Donante 008"),
        ("B-", 0, 450, "Donante 009"),   // vence HOY → no apta
        ("AB+", 35, 450, "Donante 010"),
        ("AB-", 12, 450, "Donante 011"),
        ("A-", -2, 450, "Donante 012"),  // vencida
        ("O+", 1, 450, "Donante 013"),
        ("B+", 40, 450, "Donante 014"),
    ];
    for (g, d, v, don) in datos {
        let vence = (hoy + Duration::days(d)).to_string();
        db::insertar_unidad(c, g, &vence, v, don)?;
    }
    Ok(datos.len())
}
