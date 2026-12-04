# HemoProof — Banco de sangre verificado con Proof-Driven Development

Aplicación demostrativa del ciclo completo **PDD (Proof-Driven Development)**, siguiendo el
flujo de **PDD Kit** de Microsoft Research, aplicada a un problema de salud donde un error de
software puede costar una vida: **asignar la bolsa de sangre correcta a un paciente**.

> Un agente de IA escribe el código. El humano solo aprueba la **especificación** (≈40 líneas).
> **Verus** demuestra matemáticamente que el código cumple la especificación **para todas las
> entradas posibles**, y los **mutantes** demuestran que la especificación no es "de adorno".

| Garantía | Cómo |
|---|---|
| Nunca se asigna sangre ABO o Rh incompatible | Demostrado con Verus (R1, R2, R4) |
| Nunca se usa una unidad vencida (ni la que vence hoy) | Demostrado con Verus (R3) |
| Se entrega la unidad apta que vence primero (FEFO) | Demostrado con Verus (R5) |
| "No hay unidad" significa que de verdad no había ninguna | Demostrado con Verus (R5) |
| La especificación detecta bugs reales | 8 mutantes, todos rechazados |
| BD, reloj, texto y HTTP | Frontera de confianza T1–T6, cada pieza con tests |

## Arquitectura

```
┌────────────────────────────┐
│  Frontend React (Vite)     │  frontend/
└─────────────┬──────────────┘
              │ /api
┌─────────────▼──────────────┐
│  Backend Axum (Rust)       │  backend/src/api.rs      (T6)
└──────┬───────────────┬─────┘
       │               │
┌──────▼───────┐ ┌─────▼────────────────────┐
│ Frontera de  │ │ Núcleo VERIFICADO (Verus)│  verified/src/lib.rs
│ confianza    │ │  puede_transfundir()     │
│ SQLite, reloj│ │  seleccionar_unidad()    │
│ T1–T5 + tests│ │  + lemas L1–L5           │
└──────────────┘ └──────────────────────────┘
        ▲                    ▲
        └──── CI: GitHub Actions (Verus + mutantes + tests) ────┘
```

## El ciclo PDD en este repositorio

| Paso | Artefacto |
|---|---|
| 1. Revisar la intención | [`pdd/01_intencion.md`](pdd/01_intencion.md) |
| 2. Dividir la intención | [`pdd/02_division.md`](pdd/02_division.md) |
| 3. Generar verificaciones | [`verified/src/lib.rs`](verified/src/lib.rs) |
| 4. Aprobar la especificación | [`pdd/03_aprobacion_spec.md`](pdd/03_aprobacion_spec.md) |
| 5. Buscar huecos (mutantes) | [`mutants/mutantes.json`](mutants/mutantes.json), `scripts/mutantes.mjs` |
| 6. Frontera de confianza | [`pdd/04_frontera_confianza.md`](pdd/04_frontera_confianza.md), `backend/src/tcb/` |
| 7. Integración continua | [`.github/workflows/pdd.yml`](.github/workflows/pdd.yml) |

## Requisitos

- [Rust](https://rustup.rs) (stable)
- [Node.js](https://nodejs.org) 20 o superior
- [Verus](https://github.com/verus-lang/verus/releases/latest), por ejemplo descomprimido en `C:\verus\`
  (los scripts lo buscan ahí, o en la variable de entorno `VERUS`)

## Cómo ejecutar (Windows / PowerShell)

```powershell
# 1. Verificación formal (paso 3) y mutantes (paso 5)
npm run verificar
npm run mutantes

# 2. Tests de la frontera de confianza
cargo test --workspace

# 3. Aplicación: compilar el frontend una vez y levantar el backend
npm run frontend:instalar
npm run build
cargo run -p backend
#   → abrir http://127.0.0.1:3000
```

Modo desarrollo (recarga en caliente): `cargo run -p backend` en una terminal y
`npm run frontend` en otra → http://localhost:5173

## Demostración rápida

1. **Inventario**: unidades vigentes, por vencer y vencidas (datos ficticios).
2. **Solicitar transfusión** → paciente `O-`: se asigna la O- que vence primero. Repetir hasta agotar → "Sin unidad segura".
3. Cambiar la **fecha simulada** (arriba a la derecha) y ver cómo las unidades pasan a vencidas.
4. **Compatibilidad**: matriz 8×8 generada por las funciones verificadas.
5. **Evidencia PDD**: trazabilidad, resultado de Verus y de los mutantes.
6. Romper una regla en `verified/src/lib.rs` (p. ej. `FactorRh::Negativo => true`) y ejecutar `npm run verificar`: Verus lo rechaza.

## Referencias

- Microsoft Research (2026). *Formally verifying agent-written full-stack web apps with PDD Kit.*
- Lattuada, A. et al. *Verus: Verifying Rust Programs using Linear Ghost Types.* OOPSLA 2023.
- Verus: https://github.com/verus-lang/verus

---
*Prototipo académico — datos ficticios — no usar para decisiones clínicas reales.*
