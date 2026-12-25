//! Ambordo per Windows: il nucleo in una finestra WinUI 3.

// Nella versione finale niente finestra nera del terminale.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(windows)]
mod finestra;

#[cfg(windows)]
fn main() {
    finestra::avvia();
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Questa è la finestra per Windows: sugli altri sistemi c'è ambordo-cli.");
}
