# Paso 2 — División de la intención

Cada respuesta del paso 1 se clasifica según **cómo** se va a garantizar:

| Clase | Significado | Herramienta |
|---|---|---|
| **Formal** | Se puede escribir como fórmula lógica sobre datos del dominio. | Verus (`spec fn` + `ensures`) |
| **Confiado** | Depende de algo que Verus no puede ver (BD, reloj, red, texto). Se asume y se respalda con tests. | Tests de Rust + declaración en `04_frontera_confianza.md` |
| **Empírico** | Comportamiento observable de interfaz o validación. | Tests / prueba manual |

## Resultado de la división

### Formalizable → `verified/src/lib.rs`

| Id | Especificación (Verus) |
|---|---|
| R1 | `abo_compatible_spec(d, r) = d == O ∨ r == AB ∨ d == r` |
| R2 | `rh_compatible_spec(d, r) = d == Negativo ∨ r == Positivo` |
| R3 | `vigente_spec(u, hoy) = hoy < u.vence` |
| R4 | `transfusion_segura(u, abo, rh, hoy) = R1 ∧ R2 ∧ R3` |
| R5 | `seleccion_correcta(inv, abo, rh, hoy, r)`: si `r = Some(i)` → `inv[i]` es segura y ninguna segura vence antes; si `r = None` → ninguna es segura |

Además se agregan **lemas** (L1–L5) que no son requisitos nuevos: son *preguntas de control*
sobre la especificación ("¿la spec realmente dice que O- es universal?"). Si un lema no se
pudiera demostrar, la especificación estaría mal escrita.

### No formalizable → frontera de confianza (T1–T6)

| Id | Por qué no se puede demostrar | Cómo se respalda |
|---|---|---|
| T1 | El texto "A+" viene de la web; Verus razona sobre enums. | Test de ida y vuelta de los 8 grupos + textos inválidos |
| T2 | El reloj es del sistema operativo. | Test de fecha razonable; fecha simulada en la demo |
| T3 | `chrono` no está verificado. | Test de monotonía (800 días consecutivos) |
| T4 | La consulta SQL la ejecuta SQLite. | Test: una unidad transfundida no vuelve a aparecer |
| T5 | Transacciones de SQLite. | Test: segundo uso de la misma bolsa falla y no deja rastro |
| T6 | El handler HTTP (Axum) une todo. | Test de extremo a extremo del handler |

### Empírico

| Id | Evidencia |
|---|---|
| I1 | `t6_rechaza_datos_invalidos`, `t1_rechaza_textos_invalidos`, `fecha_invalida_se_rechaza` |
| I2 | Prueba manual en la interfaz (video demostrativo) |
