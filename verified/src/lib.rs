//! # Núcleo verificado del Banco de Sangre (enfoque PDD)
//!
//! Este archivo es la parte del sistema que **Verus demuestra formalmente**.
//! Tiene tres tipos de código:
//!
//! - `spec fn`  → la regla médica escrita como fórmula. Es lo que revisa y firma el humano
//!                (ver `pdd/03_aprobacion_spec.md`). No se ejecuta.
//! - `fn`       → el código real que ejecuta el backend. Lo escribe el agente de IA.
//! - `proof fn` → lemas: propiedades de seguridad demostradas sobre la especificación.
//!
//! Verificar:   verus --crate-type=lib verified/src/lib.rs
//! Compilar:    cargo build   (Verus/vstd borran spec y proof; queda Rust normal)

use vstd::prelude::*;

verus! {

// ════════════════════════════════════════════════════════════════════════════
//  TIPOS DEL DOMINIO
// ════════════════════════════════════════════════════════════════════════════

/// Grupo sanguíneo del sistema ABO.
#[derive(Clone, Copy)]
pub enum GrupoAbo {
    O,
    A,
    B,
    AB,
}

/// Factor Rh (antígeno D).
#[derive(Clone, Copy)]
pub enum FactorRh {
    Positivo,
    Negativo,
}

/// Unidad de glóbulos rojos almacenada en el banco.
/// `vence` es la fecha de vencimiento expresada como número de día
/// (la conversión fecha → número la hace el backend: pieza confiada T3).
#[derive(Clone, Copy)]
pub struct Unidad {
    pub id: u64,
    pub abo: GrupoAbo,
    pub rh: FactorRh,
    pub vence: u32,
}

// ════════════════════════════════════════════════════════════════════════════
//  ESPECIFICACIÓN  (lo que firma el humano — paso 4 del ciclo PDD)
// ════════════════════════════════════════════════════════════════════════════

/// R1 — Compatibilidad ABO.
/// O es donante universal, AB es receptor universal, y cada grupo puede recibir de sí mismo.
pub open spec fn abo_compatible_spec(donante: GrupoAbo, receptor: GrupoAbo) -> bool {
    donante == GrupoAbo::O
    || receptor == GrupoAbo::AB
    || donante == receptor
}

/// R2 — Compatibilidad Rh.
/// Un Rh negativo puede dar a todos; un Rh positivo solo a Rh positivo.
pub open spec fn rh_compatible_spec(donante: FactorRh, receptor: FactorRh) -> bool {
    donante == FactorRh::Negativo || receptor == FactorRh::Positivo
}

/// R3 — Vigencia.
/// Una unidad sirve solo si HOY es estrictamente anterior a su fecha de vencimiento
/// (una unidad que vence hoy YA NO se transfunde — decisión tomada en el paso 1).
pub open spec fn vigente_spec(u: Unidad, hoy: u32) -> bool {
    hoy < u.vence
}

/// R4 — Transfusión segura  ⇔  R1 ∧ R2 ∧ R3.
pub open spec fn transfusion_segura(u: Unidad, rec_abo: GrupoAbo, rec_rh: FactorRh, hoy: u32) -> bool {
    abo_compatible_spec(u.abo, rec_abo)
    && rh_compatible_spec(u.rh, rec_rh)
    && vigente_spec(u, hoy)
}

/// R5 — Selección FEFO ("First Expired, First Out"):
/// si hay unidades aptas, se elige la que vence primero (reduce el desperdicio);
/// si no se elige ninguna, es porque NINGUNA unidad del inventario era apta.
pub open spec fn seleccion_correcta(
    inv: Seq<Unidad>, rec_abo: GrupoAbo, rec_rh: FactorRh, hoy: u32, r: Option<usize>,
) -> bool {
    match r {
        Some(i) => (i < inv.len())
            && transfusion_segura(inv[i as int], rec_abo, rec_rh, hoy)
            && (forall|j: int| 0 <= j < inv.len() && #[trigger] transfusion_segura(inv[j], rec_abo, rec_rh, hoy)
                    ==> inv[i as int].vence <= inv[j].vence),
        None => forall|j: int| 0 <= j < inv.len() ==> !#[trigger] transfusion_segura(inv[j], rec_abo, rec_rh, hoy),
    }
}

// ════════════════════════════════════════════════════════════════════════════
//  IMPLEMENTACIÓN  (lo que escribe el agente — Verus demuestra que cumple la spec)
// ════════════════════════════════════════════════════════════════════════════

/// Implementa R1. Verus demuestra:  resultado ⇔ abo_compatible_spec.
pub fn abo_compatible(donante: GrupoAbo, receptor: GrupoAbo) -> (res: bool)
    ensures
        res == abo_compatible_spec(donante, receptor),
{
    match donante {
        GrupoAbo::O => true,
        GrupoAbo::A => match receptor {
            GrupoAbo::A => true,
            GrupoAbo::AB => true,
            _ => false,
        },
        GrupoAbo::B => match receptor {
            GrupoAbo::B => true,
            GrupoAbo::AB => true,
            _ => false,
        },
        GrupoAbo::AB => match receptor {
            GrupoAbo::AB => true,
            _ => false,
        },
    }
}

/// Implementa R2. Verus demuestra:  resultado ⇔ rh_compatible_spec.
pub fn rh_compatible(donante: FactorRh, receptor: FactorRh) -> (res: bool)
    ensures
        res == rh_compatible_spec(donante, receptor),
{
    match donante {
        FactorRh::Negativo => true,
        FactorRh::Positivo => match receptor {
            FactorRh::Positivo => true,
            FactorRh::Negativo => false,
        },
    }
}

/// Implementa R3. Verus demuestra:  resultado ⇔ vigente_spec.
pub fn vigente(u: Unidad, hoy: u32) -> (res: bool)
    ensures
        res == vigente_spec(u, hoy),
{
    hoy < u.vence
}

/// Implementa R4. Verus demuestra:  resultado ⇔ transfusion_segura
/// (para TODAS las combinaciones posibles de grupo, Rh y fechas).
pub fn puede_transfundir(u: Unidad, rec_abo: GrupoAbo, rec_rh: FactorRh, hoy: u32) -> (res: bool)
    ensures
        res == transfusion_segura(u, rec_abo, rec_rh, hoy),
{
    abo_compatible(u.abo, rec_abo) && rh_compatible(u.rh, rec_rh) && vigente(u, hoy)
}

/// Implementa R5: recorre el inventario y elige la unidad apta que vence primero.
/// Verus demuestra `seleccion_correcta` para CUALQUIER inventario.
pub fn seleccionar_unidad(inv: &Vec<Unidad>, rec_abo: GrupoAbo, rec_rh: FactorRh, hoy: u32) -> (r: Option<usize>)
    ensures
        seleccion_correcta(inv@, rec_abo, rec_rh, hoy, r),
{
    let mut mejor: Option<usize> = None;
    let mut i: usize = 0;
    while i < inv.len()
        invariant
            i <= inv.len(),
            match mejor {
                Some(m) => (m < i)
                    && transfusion_segura(inv@[m as int], rec_abo, rec_rh, hoy)
                    && (forall|j: int| 0 <= j < i && #[trigger] transfusion_segura(inv@[j], rec_abo, rec_rh, hoy)
                            ==> inv@[m as int].vence <= inv@[j].vence),
                None => forall|j: int| 0 <= j < i ==> !#[trigger] transfusion_segura(inv@[j], rec_abo, rec_rh, hoy),
            },
        decreases inv.len() - i,
    {
        let u = inv[i];
        if puede_transfundir(u, rec_abo, rec_rh, hoy) {
            match mejor {
                None => {
                    mejor = Some(i);
                },
                Some(m) => {
                    if u.vence < inv[m].vence {
                        mejor = Some(i);
                    }
                },
            }
        }
        i = i + 1;
    }
    mejor
}

// ════════════════════════════════════════════════════════════════════════════
//  LEMAS DE SEGURIDAD  (proof fn: propiedades demostradas sobre la especificación)
//  Sirven para comprobar que la spec dice lo que el médico espera
//  (protegen contra la "vibe verification": spec válida pero que no captura la intención).
// ════════════════════════════════════════════════════════════════════════════

/// L1 — O negativo es donante universal: es compatible con cualquier receptor.
pub proof fn lema_o_negativo_donante_universal(rec_abo: GrupoAbo, rec_rh: FactorRh)
    ensures
        abo_compatible_spec(GrupoAbo::O, rec_abo),
        rh_compatible_spec(FactorRh::Negativo, rec_rh),
{
}

/// L2 — AB positivo es receptor universal: puede recibir de cualquier donante.
pub proof fn lema_ab_positivo_receptor_universal(don_abo: GrupoAbo, don_rh: FactorRh)
    ensures
        abo_compatible_spec(don_abo, GrupoAbo::AB),
        rh_compatible_spec(don_rh, FactorRh::Positivo),
{
}

/// L3 — Nunca se transfunde sangre Rh positivo a un paciente Rh negativo.
pub proof fn lema_nunca_rh_positivo_a_negativo(u: Unidad, rec_abo: GrupoAbo, hoy: u32)
    requires
        u.rh == FactorRh::Positivo,
    ensures
        !transfusion_segura(u, rec_abo, FactorRh::Negativo, hoy),
{
}

/// L4 — Un paciente O solo puede recibir sangre O.
pub proof fn lema_receptor_o_solo_recibe_o(u: Unidad, rec_rh: FactorRh, hoy: u32)
    requires
        transfusion_segura(u, GrupoAbo::O, rec_rh, hoy),
    ensures
        u.abo == GrupoAbo::O,
{
}

/// L5 — Una unidad vencida (o que vence hoy) nunca se transfunde, sea cual sea el grupo.
pub proof fn lema_vencida_nunca_se_usa(u: Unidad, rec_abo: GrupoAbo, rec_rh: FactorRh, hoy: u32)
    requires
        u.vence <= hoy,
    ensures
        !transfusion_segura(u, rec_abo, rec_rh, hoy),
{
}

} // verus!

// ════════════════════════════════════════════════════════════════════════════
//  TESTS EMPÍRICOS (complementan la prueba: documentan ejemplos concretos)
//  La prueba formal ya cubre todos los casos; estos tests son ejemplos legibles.
// ════════════════════════════════════════════════════════════════════════════
#[cfg(test)]
mod tests {
    use super::*;

    const TODOS_ABO: [GrupoAbo; 4] = [GrupoAbo::O, GrupoAbo::A, GrupoAbo::B, GrupoAbo::AB];
    const TODOS_RH: [FactorRh; 2] = [FactorRh::Positivo, FactorRh::Negativo];

    fn u(id: u64, abo: GrupoAbo, rh: FactorRh, vence: u32) -> Unidad {
        Unidad { id, abo, rh, vence }
    }

    #[test]
    fn tabla_abo_clasica() {
        // Tabla médica estándar de compatibilidad de glóbulos rojos.
        let esperado = [
            // receptor:   O      A      B      AB
            /* O  */ [true, true, true, true],
            /* A  */ [false, true, false, true],
            /* B  */ [false, false, true, true],
            /* AB */ [false, false, false, true],
        ];
        for (i, d) in TODOS_ABO.iter().enumerate() {
            for (j, r) in TODOS_ABO.iter().enumerate() {
                assert_eq!(abo_compatible(*d, *r), esperado[i][j]);
            }
        }
    }

    #[test]
    fn rh_negativo_no_recibe_positivo() {
        assert!(!rh_compatible(FactorRh::Positivo, FactorRh::Negativo));
        assert!(rh_compatible(FactorRh::Negativo, FactorRh::Positivo));
    }

    #[test]
    fn o_negativo_es_universal() {
        for r in TODOS_ABO {
            for rh in TODOS_RH {
                assert!(puede_transfundir(u(1, GrupoAbo::O, FactorRh::Negativo, 100), r, rh, 50));
            }
        }
    }

    #[test]
    fn unidad_que_vence_hoy_no_sirve() {
        let x = u(1, GrupoAbo::O, FactorRh::Negativo, 100);
        assert!(!puede_transfundir(x, GrupoAbo::A, FactorRh::Positivo, 100));
        assert!(puede_transfundir(x, GrupoAbo::A, FactorRh::Positivo, 99));
    }

    #[test]
    fn fefo_elige_la_que_vence_primero() {
        let inv = vec![
            u(1, GrupoAbo::A, FactorRh::Positivo, 300),
            u(2, GrupoAbo::B, FactorRh::Positivo, 150), // incompatible para A+
            u(3, GrupoAbo::O, FactorRh::Negativo, 200),
            u(4, GrupoAbo::A, FactorRh::Negativo, 90), // vencida
        ];
        assert_eq!(seleccionar_unidad(&inv, GrupoAbo::A, FactorRh::Positivo, 100), Some(2));
    }

    #[test]
    fn sin_unidades_aptas_devuelve_none() {
        let inv = vec![u(1, GrupoAbo::A, FactorRh::Positivo, 300), u(2, GrupoAbo::B, FactorRh::Negativo, 300)];
        assert_eq!(seleccionar_unidad(&inv, GrupoAbo::O, FactorRh::Negativo, 100), None);
        assert_eq!(seleccionar_unidad(&Vec::new(), GrupoAbo::AB, FactorRh::Positivo, 1), None);
    }
}
