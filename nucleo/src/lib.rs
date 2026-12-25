//! Il nucleo di Ambordo: genera le cartelle della tombola e le impagina in un PDF A4.
//! Nessuna interfaccia: la finestra per Windows sta in `winui/`, il comando in `cli/`.

mod cartelle;
mod impostazioni;
mod pdf;
mod testi;

use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::path::Path;

pub use cartelle::{Cartella, Foglio, Numeri, PER_FOGLIO, genera};
pub use impostazioni::Impostazioni;
pub use pdf::crea as crea_pdf;
pub use rustbox::{Lingua, lingua};
pub use testi::{Testo, t};

pub const MAX_FOGLI: usize = 500;

/// Un seme diverso a ogni chiamata.
pub fn seme_casuale() -> u64 {
    RandomState::new().build_hasher().finish()
}

/// Apre un file con il programma predefinito del sistema.
pub fn apri_file(percorso: &Path) -> std::io::Result<()> {
    let programma = if cfg!(windows) {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    std::process::Command::new(programma)
        .arg(std::path::absolute(percorso)?)
        .spawn()
        .map(|_| ())
}
