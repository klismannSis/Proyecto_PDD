# Paso 4 — Aprobación de la especificación

> La idea central de PDD: el humano **no revisa las ~1 500 líneas** del sistema.
> Revisa y firma **solo la especificación** (≈ 40 líneas de `spec fn`), y Verus garantiza
> que el código del agente la cumple para todas las entradas.

## Especificación revisada (`verified/src/lib.rs`, sección ESPECIFICACIÓN)

```rust
pub open spec fn abo_compatible_spec(donante: GrupoAbo, receptor: GrupoAbo) -> bool {
    donante == GrupoAbo::O || receptor == GrupoAbo::AB || donante == receptor
}

pub open spec fn rh_compatible_spec(donante: FactorRh, receptor: FactorRh) -> bool {
    donante == FactorRh::Negativo || receptor == FactorRh::Positivo
}

pub open spec fn vigente_spec(u: Unidad, hoy: u32) -> bool {
    hoy < u.vence
}

pub open spec fn transfusion_segura(u: Unidad, rec_abo: GrupoAbo, rec_rh: FactorRh, hoy: u32) -> bool {
    abo_compatible_spec(u.abo, rec_abo) && rh_compatible_spec(u.rh, rec_rh) && vigente_spec(u, hoy)
}

pub open spec fn seleccion_correcta(inv: Seq<Unidad>, rec_abo, rec_rh, hoy, r: Option<usize>) -> bool {
    match r {
        Some(i) => i < inv.len()
            && transfusion_segura(inv[i], rec_abo, rec_rh, hoy)
            && forall|j| 0 <= j < inv.len() && transfusion_segura(inv[j], ...) ==> inv[i].vence <= inv[j].vence,
        None => forall|j| 0 <= j < inv.len() ==> !transfusion_segura(inv[j], ...),
    }
}
```

## Lista de control del revisor

| Pregunta | Verificado por | ✔ |
|---|---|---|
| ¿O- puede dar a todos? | Lema L1 | ✔ |
| ¿AB+ puede recibir de todos? | Lema L2 | ✔ |
| ¿Es imposible Rh+ → Rh-? | Lema L3 | ✔ |
| ¿Un paciente O solo recibe O? | Lema L4 | ✔ |
| ¿Una unidad vencida nunca se usa? | Lema L5 | ✔ |
| ¿La unidad que vence hoy queda excluida? (`<`, no `<=`) | Lectura de R3 + mutante M4 | ✔ |
| ¿"Ninguna" significa de verdad ninguna? | Rama `None` de R5 + mutante M7 | ✔ |
| ¿Se elige la que vence primero? | Rama `Some` de R5 + mutante M6 | ✔ |

## Contratos de las funciones ejecutables (lo que Verus demuestra)

| Función (escrita por el agente) | Contrato |
|---|---|
| `abo_compatible` | `ensures res == abo_compatible_spec(donante, receptor)` |
| `rh_compatible` | `ensures res == rh_compatible_spec(donante, receptor)` |
| `vigente` | `ensures res == vigente_spec(u, hoy)` |
| `puede_transfundir` | `ensures res == transfusion_segura(u, rec_abo, rec_rh, hoy)` |
| `seleccionar_unidad` | `ensures seleccion_correcta(inv@, rec_abo, rec_rh, hoy, r)` |

Al ser `==` (y no solo `==>`), cada contrato es un **si y solo si**: el código no puede ser
ni más permisivo ni más restrictivo que la regla aprobada.

## Plan de tareas derivado (grafo)

```
[1] Tipos del dominio ──► [2] spec R1–R5 ──► [3] lemas L1–L5
                                   │
                                   ├──► [4] código + prueba (verified/)
                                   │            │
                                   │            └──► [6] backend: handler T6 usa seleccionar_unidad
[5] frontera de confianza T1–T5 ───┘                          │
                                                              └──► [7] CI: verus + mutantes + tests
```

**Aprobado por:** ______________________   **Fecha:** ____________
