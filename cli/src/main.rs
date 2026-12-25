//! Ambordo da terminale: `ambordo-cli 20 -o festa.pdf --apri`.

use std::fs::OpenOptions;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use ambordo_nucleo::{
    MAX_FOGLI, Numeri, PER_FOGLIO, Testo, apri_file, crea_pdf, genera, lingua, seme_casuale, t,
};

struct Opzioni {
    fogli: usize,
    per_foglio: usize,
    numeri: Numeri,
    spunte: bool,
    output: Option<PathBuf>,
    seme: u64,
    apri: bool,
}

/// Un testo con il suo valore al posto di `{}`.
fn con(testo: Testo, valore: impl ToString) -> String {
    t(testo, lingua()).replace("{}", &valore.to_string())
}

/// `Ok(None)` se si chiede l'aiuto; `Err` con l'argomento sbagliato.
fn leggi_argomenti(mut args: impl Iterator<Item = String>) -> Result<Option<Opzioni>, String> {
    let mut fogli = None;
    let mut o = Opzioni {
        fogli: 6,
        per_foglio: 6,
        numeri: Numeri::Serie,
        spunte: false,
        output: None,
        seme: seme_casuale(),
        apri: false,
    };
    while let Some(a) = args.next() {
        match a.as_str() {
            "-h" | "--help" => return Ok(None),
            "-a" | "--apri" => o.apri = true,
            "-c" | "--a-caso" => o.numeri = Numeri::Caso,
            "-r" | "--spunte" => o.spunte = true,
            "-p" | "--per-foglio" => {
                o.per_foglio = args
                    .next()
                    .and_then(|n| n.parse().ok())
                    .filter(|n| PER_FOGLIO.contains(n))
                    .ok_or(a)?
            }
            "-o" | "--output" => o.output = Some(args.next().ok_or(a)?.into()),
            "-s" | "--seme" => o.seme = args.next().and_then(|s| s.parse().ok()).ok_or(a)?,
            _ => match a.parse() {
                Ok(n) if fogli.is_none() && (1..=MAX_FOGLI).contains(&n) => fogli = Some(n),
                _ => return Err(a),
            },
        }
    }
    o.fogli = fogli.unwrap_or(o.fogli);
    Ok(Some(o))
}

/// Salva senza mai sovrascrivere: senza un nome scelto prova ambordo.pdf,
/// ambordo-2.pdf, ambordo-3.pdf, ...
fn salva(scelto: Option<PathBuf>, dati: &[u8]) -> io::Result<PathBuf> {
    let mut n = 1;
    loop {
        let percorso = match &scelto {
            Some(p) => p.clone(),
            None if n == 1 => "ambordo.pdf".into(),
            None => format!("ambordo-{n}.pdf").into(),
        };
        match OpenOptions::new().write(true).create_new(true).open(&percorso) {
            Ok(mut f) => return f.write_all(dati).map(|()| percorso),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists && scelto.is_none() => n += 1,
            Err(e) => return Err(e),
        }
    }
}

fn esegui(o: Opzioni) -> Result<(), String> {
    let fogli = genera(o.fogli, o.per_foglio, o.numeri, o.seme);
    let pdf = crea_pdf(&fogli, o.spunte, lingua());
    let percorso = salva(o.output, &pdf).map_err(|e| con(Testo::NonSalvato, e))?;
    println!("{}", con(Testo::Creato, percorso.display()));
    println!("{}", con(Testo::Seme, o.seme));
    println!("{}", t(Testo::Consiglio, lingua()));
    if o.apri {
        apri_file(&percorso).map_err(|e| con(Testo::NonAperto, e))?;
    }
    Ok(())
}

fn main() -> ExitCode {
    let esito = match leggi_argomenti(std::env::args().skip(1)) {
        Ok(None) => {
            println!("Ambordo {}\n\n{}", env!("CARGO_PKG_VERSION"), t(Testo::Aiuto, lingua()));
            Ok(())
        }
        Ok(Some(o)) => esegui(o),
        Err(a) => Err(format!("{}\n\n{}", con(Testo::ArgomentoErrato, a), t(Testo::Aiuto, lingua()))),
    };
    match esito {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
