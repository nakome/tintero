//! Tintero: editor de código portable.
#![allow(deprecated)]
pub mod buffer;
pub mod icono;
pub mod ui;
pub mod config;
pub mod format;
pub mod gestor;
pub mod git;
pub mod indent;
pub mod ops;
pub mod plugins;
pub mod atajo;
pub mod completar;
pub mod marcado;
pub mod plegado;
pub mod previa;
pub mod snippets;
pub mod syntax;
pub mod terminal;
pub mod theme;
pub mod util;

#[cfg(test)]
mod tests;
