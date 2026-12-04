//! T1 — Mapeo texto ↔ tipos verificados (pieza CONFIADA).
//!
//! Verus razona sobre `GrupoAbo` y `FactorRh`. Pero la web y la base de datos
//! usan texto ("A+", "O-"). Esta conversión NO está demostrada formalmente,
//! así que se declara en la frontera de confianza y se respalda con tests.

use verified::{FactorRh, GrupoAbo};

/// Convierte "A+", "o-", "AB+" ... en los tipos del núcleo verificado.
pub fn parse_grupo(texto: &str) -> Result<(GrupoAbo, FactorRh), String> {
    let t = texto.trim().to_uppercase();
    let (abo_txt, rh_txt) = if let Some(s) = t.strip_suffix('+') {
        (s, FactorRh::Positivo)
    } else if let Some(s) = t.strip_suffix('-') {
        (s, FactorRh::Negativo)
    } else {
        return Err(format!("Grupo '{texto}' inválido: debe terminar en + o -"));
    };
    let abo = match abo_txt {
        "O" => GrupoAbo::O,
        "A" => GrupoAbo::A,
        "B" => GrupoAbo::B,
        "AB" => GrupoAbo::AB,
        _ => return Err(format!("Grupo ABO '{abo_txt}' inválido: use O, A, B o AB")),
    };
    Ok((abo, rh_txt))
}

pub fn abo_a_texto(abo: GrupoAbo) -> &'static str {
    match abo {
        GrupoAbo::O => "O",
        GrupoAbo::A => "A",
        GrupoAbo::B => "B",
        GrupoAbo::AB => "AB",
    }
}

pub fn rh_a_texto(rh: FactorRh) -> &'static str {
    match rh {
        FactorRh::Positivo => "+",
        FactorRh::Negativo => "-",
    }
}

pub fn grupo_a_texto(abo: GrupoAbo, rh: FactorRh) -> String {
    format!("{}{}", abo_a_texto(abo), rh_a_texto(rh))
}

pub const TODOS_LOS_GRUPOS: [&str; 8] = ["O-", "O+", "A-", "A+", "B-", "B+", "AB-", "AB+"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn t1_ida_y_vuelta_de_los_8_grupos() {
        for g in TODOS_LOS_GRUPOS {
            let (abo, rh) = parse_grupo(g).unwrap();
            assert_eq!(grupo_a_texto(abo, rh), g);
        }
    }

    #[test]
    fn t1_acepta_minusculas_y_espacios() {
        let (abo, rh) = parse_grupo("  ab+ ").unwrap();
        assert_eq!(grupo_a_texto(abo, rh), "AB+");
    }

    #[test]
    fn t1_rechaza_textos_invalidos() {
        for malo in ["", "A", "C+", "ABO-", "+", "0-", "A+-"] {
            assert!(parse_grupo(malo).is_err(), "debería rechazar {malo:?}");
        }
    }
}
