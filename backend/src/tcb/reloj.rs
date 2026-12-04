//! T2 — Reloj del sistema y T3 — Conversión fecha → número de día (piezas CONFIADAS).
//!
//! El núcleo verificado compara números de día (`hoy < u.vence`).
//! Que esos números representen bien las fechas reales es una suposición:
//! la conversión debe ser monótona (fecha posterior ⇒ número mayor).

use chrono::{Datelike, Local, NaiveDate};

/// T2: fecha de hoy según el reloj del sistema.
pub fn hoy() -> NaiveDate {
    Local::now().date_naive()
}

/// Lee "YYYY-MM-DD".
pub fn parse_fecha(texto: &str) -> Result<NaiveDate, String> {
    NaiveDate::parse_from_str(texto.trim(), "%Y-%m-%d")
        .map_err(|_| format!("Fecha '{texto}' inválida: use el formato AAAA-MM-DD"))
}

/// T3: fecha → número de día (días desde el 1 de enero del año 1).
pub fn fecha_a_dia(f: NaiveDate) -> Result<u32, String> {
    u32::try_from(f.num_days_from_ce()).map_err(|_| format!("Fecha fuera de rango: {f}"))
}

/// Resuelve la fecha a usar: la simulada (para la demo) o la del reloj.
pub fn hoy_o_simulada(simulada: Option<&str>) -> Result<NaiveDate, String> {
    match simulada {
        Some(s) if !s.trim().is_empty() => parse_fecha(s),
        _ => Ok(hoy()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn t3_es_monotona_dia_a_dia() {
        let mut f = parse_fecha("2026-01-01").unwrap();
        let mut anterior = fecha_a_dia(f).unwrap();
        for _ in 0..800 {
            f = f.succ_opt().unwrap();
            let actual = fecha_a_dia(f).unwrap();
            assert_eq!(actual, anterior + 1, "cada día suma exactamente 1");
            anterior = actual;
        }
    }

    #[test]
    fn t3_respeta_el_orden_de_las_fechas() {
        let a = fecha_a_dia(parse_fecha("2026-12-03").unwrap()).unwrap();
        let b = fecha_a_dia(parse_fecha("2026-12-04").unwrap()).unwrap();
        let c = fecha_a_dia(parse_fecha("2027-02-28").unwrap()).unwrap();
        assert!(a < b && b < c);
    }

    #[test]
    fn t2_hoy_es_una_fecha_razonable() {
        let h = hoy();
        assert!(h >= parse_fecha("2024-01-01").unwrap());
    }

    #[test]
    fn fecha_invalida_se_rechaza() {
        assert!(parse_fecha("2026-13-01").is_err());
        assert!(parse_fecha("03/12/2026").is_err());
        assert_eq!(hoy_o_simulada(Some("2026-12-04")).unwrap(), parse_fecha("2026-12-04").unwrap());
    }
}
