# Paso 1 — Revisión de la intención

> En PDD Kit, el desarrollador no escribe la especificación formal directamente: responde
> **preguntas en lenguaje natural** que el agente plantea. Las respuestas forman este
> documento de intención, que luego se convierte en especificación (paso 2).

**Sistema:** HemoProof — módulo de asignación de unidades de glóbulos rojos de un banco de sangre.
**Rol que responde:** responsable del banco de sangre (en el proyecto académico, el autor).
**Agente:** Claude (asistente de IA) en el papel de agente de codificación.

## Preguntas del agente y respuestas

| # | Pregunta del agente | Respuesta (intención aprobada) | Va a… |
|---|---|---|---|
| P1 | ¿Qué grupos ABO puede recibir cada paciente? | Regla clásica de glóbulos rojos: O da a todos, AB recibe de todos, cada grupo recibe de sí mismo. | R1 (formal) |
| P2 | ¿Un paciente Rh negativo puede recibir sangre Rh positivo en algún caso? | **No.** Nunca, en este sistema. Rh negativo sí puede dar a Rh positivo. | R2 (formal) |
| P3 | Una unidad que vence **hoy**, ¿todavía se puede usar? | **No.** Solo si hoy es estrictamente anterior a la fecha de vencimiento. | R3 (formal) |
| P4 | ¿Basta con que se cumpla una regla, o deben cumplirse todas? | Todas: grupo ABO, Rh y vigencia a la vez. Y si las tres se cumplen, la unidad es apta (si y solo si). | R4 (formal) |
| P5 | Si hay varias unidades aptas, ¿cuál se entrega? | La que **vence primero** (FEFO: *First Expired, First Out*) para reducir desperdicio. | R5 (formal) |
| P6 | Si el sistema responde "no hay unidad", ¿qué debe garantizar? | Que de verdad ninguna unidad del inventario era apta (no puede "olvidarse" de revisar una). | R5 (formal) |
| P7 | ¿Puede el personal elegir manualmente otra bolsa? | No. La elección la hace el sistema para evitar el error humano. | Diseño de la UI |
| P8 | ¿Se puede usar dos veces la misma bolsa? | No. Una vez transfundida queda fuera del inventario. | T4, T5 (confiado + test) |
| P9 | ¿Qué fecha se usa como "hoy"? | El reloj del servidor. Para la demostración se permite simular una fecha. | T2 (confiado) |
| P10 | ¿Qué hacer con datos mal escritos (grupo "Z+", fecha inválida)? | Rechazarlos con un mensaje claro, sin tocar la base de datos. | I1 (test) |
| P11 | ¿El personal debe ver por qué se descartaron las otras unidades? | Sí, cada unidad con su chequeo ABO / Rh / vigencia. | I2 (prueba manual) |

## Decisiones explícitas (para no caer en "vibe verification")

- **P3** es una decisión de negocio, no técnica. Un agente podría haber elegido `<=`; la intención dice `<`.
  El mutante **M4** comprueba que la especificación realmente fija esta decisión.
- **P5/P6** convierten una frase vaga ("elegir una unidad buena") en dos propiedades medibles:
  *optimalidad* (la que vence primero) y *completitud* (si dice "ninguna", es verdad).

## Fuera de alcance (declarado)

- Pruebas cruzadas de laboratorio, anticuerpos irregulares, plasma y plaquetas (otras reglas de compatibilidad).
- Preferencia por grupo idéntico antes que universal (se podría añadir como R6 en otra iteración).
- Autenticación de usuarios.
