//! Núcleo do guarda-segredos (biblioteca Rust).
//!
//! Separado do binário Tauri para que os testes de integração possam usar
//! o scanner, o corretor e o verificador sem subir a interface gráfica.

pub mod cli;
pub mod fixer;
pub mod masking;
pub mod rules;
pub mod scanner;
pub mod verifier;
