//! # Frontera de confianza (Trusted Computing Base)
//!
//! Todo lo que está en esta carpeta NO está demostrado por Verus.
//! Se asume correcto, se declara en `pdd/04_frontera_confianza.md`
//! y cada pieza tiene al menos un test que la respalda.
//!
//! | Id | Pieza                                   | Archivo      |
//! |----|-----------------------------------------|--------------|
//! | T1 | Mapeo texto ↔ tipos ("A+" → GrupoAbo)   | dominio.rs   |
//! | T2 | Reloj del sistema (fecha de hoy)        | reloj.rs     |
//! | T3 | Conversión fecha → número de día        | reloj.rs     |
//! | T4 | Lectura de unidades disponibles         | db.rs        |
//! | T5 | Registro atómico de la transfusión      | db.rs        |
//! | T6 | Handler HTTP que conecta todo           | ../api.rs    |

pub mod db;
pub mod dominio;
pub mod reloj;
