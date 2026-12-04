# Paso 6 — Frontera de confianza (Trusted Computing Base)

> Una prueba formal dice: *"si las suposiciones se cumplen, el código es correcto"*.
> PDD obliga a **escribir esas suposiciones**. Las garantías del sistema son tan fuertes
> como estas piezas; por eso cada una tiene un responsable que la firma y al menos un test.

Código: `backend/src/tcb/` y `backend/src/api.rs`.

| Id | Pieza confiada | Contrato que se asume | Test que la respalda | Firma |
|---|---|---|---|---|
| T1 | `dominio::parse_grupo` | Traduce exactamente los 8 textos válidos a `(GrupoAbo, FactorRh)` y rechaza todo lo demás. | `t1_ida_y_vuelta_de_los_8_grupos`, `t1_acepta_minusculas_y_espacios`, `t1_rechaza_textos_invalidos` | ☐ |
| T2 | `reloj::hoy` | Devuelve la fecha real del servidor. | `t2_hoy_es_una_fecha_razonable` | ☐ |
| T3 | `reloj::fecha_a_dia` | Es estrictamente creciente: fecha posterior ⇒ número mayor (así `hoy < vence` en números ≡ en fechas). | `t3_es_monotona_dia_a_dia`, `t3_respeta_el_orden_de_las_fechas` | ☐ |
| T4 | `db::unidades_disponibles` | Devuelve solo unidades con estado `disponible`. | `t4_disponibles_excluye_las_transfundidas`, `t4_ida_y_vuelta_de_datos` | ☐ |
| T5 | `db::registrar_transfusion` | Marca la unidad y registra la transfusión en una sola transacción; falla si la unidad ya no estaba disponible. | `t5_no_se_puede_usar_dos_veces_la_misma_unidad` | ☐ |
| T6 | `api::solicitar_transfusion` | Pasa al núcleo el inventario real en el mismo orden y registra exactamente el índice devuelto. | `t6_handler_registra_la_unidad_elegida`, `t6_rechaza_datos_invalidos` | ☐ |

## Regla de diseño que mantiene pequeña la frontera

La **decisión médica** (¿es segura? ¿cuál se elige?) nunca se toma en la frontera de confianza.
El handler solo traduce datos y llama a `verified::seleccionar_unidad`. Si alguien quisiera
"atajar" la regla en el backend, tendría que modificar `api.rs`, que está en esta lista y en la
revisión de código.

## Cómo se reduce en el futuro

- T1: escribir `parse_grupo` dentro de `verus!` con contrato sobre `Seq<char>`.
- T3: verificar la conversión de fechas (aritmética de calendario) con Verus.
- T4/T5: modelar la tabla como un `Map` en el estado y verificar las operaciones (o usar una BD verificada).
