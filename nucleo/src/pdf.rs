//! Impaginazione A4 e scrittura del PDF, senza librerie esterne.
//! Le misure sono in millimetri dall'angolo in alto a sinistra.

use std::fmt::Write;

use crate::{Cartella, Foglio, Lingua, Testo, t};

const PT: f64 = 72.0 / 25.4;
const ALTEZZA: f64 = 297.0;
const SINISTRA: f64 = 10.0;
const DESTRA: f64 = 200.0;
const PRIMA_CARTELLA: f64 = 20.0;
/// Dall'alto della prima cartella al fondo dell'ultima.
const SPAZIO: f64 = 268.0;
/// Il meno che si lascia tra una cartella e l'altra, e tra le due colonne.
const DISTACCO: f64 = 4.4;
const CORSIA: f64 = 8.0;
const TESTATA: f64 = 5.0;
/// Il lato della casella da spuntare accanto a una riga, e quanto è staccata.
const SPUNTA: f64 = 4.5;
const STACCO_SPUNTA: f64 = 2.0;

/// Dove stanno le cartelle: fino a 6 in una colonna, di più in due.
struct Griglia {
    colonne: usize,
    /// Da una cartella a quella sotto.
    passo: f64,
    cella_l: f64,
    cella_h: f64,
    corpo: f64,
    /// Lo spazio a destra della cartella per le caselle da spuntare; 0 se non ci sono.
    spunte: f64,
}

impl Griglia {
    fn per(cartelle: usize, spunte: bool) -> Self {
        let colonne = if cartelle > 6 { 2 } else { 1 };
        let righe = cartelle.div_ceil(colonne) as f64;
        let larga = (DESTRA - SINISTRA - CORSIA * (colonne - 1) as f64) / colonne as f64;
        let spunte = if spunte { SPUNTA + STACCO_SPUNTA } else { 0.0 };
        let cella_l = (larga - spunte) / 9.0;
        let passo = (SPAZIO + DISTACCO) / righe;
        // Con poche cartelle le caselle crescono, ma non diventano più alte che larghe.
        let cella_h = ((passo - DISTACCO - TESTATA) / 3.0).min(cella_l.max(12.0));
        Griglia {
            colonne,
            passo: passo.min(TESTATA + cella_h * 3.0 + 14.0),
            cella_l,
            cella_h,
            corpo: (cella_h * 23.0 / 12.0).min(cella_l * 1.9),
            spunte,
        }
    }

    fn larga(&self) -> f64 {
        self.cella_l * 9.0
    }

    fn alta(&self) -> f64 {
        TESTATA + self.cella_h * 3.0
    }

    /// L'angolo in alto a sinistra della cartella `i`.
    fn angolo(&self, i: usize) -> (f64, f64) {
        (
            SINISTRA + (i % self.colonne) as f64 * (self.larga() + self.spunte + CORSIA),
            PRIMA_CARTELLA + (i / self.colonne) as f64 * self.passo,
        )
    }
}

/// Larghezze di Helvetica in millesimi, da spazio a `z`.
#[rustfmt::skip]
const HELVETICA: [u16; 91] = [
    278, 278, 355, 556, 556, 889, 667, 191, 333, 333, 389, 584, 278, 333, 278, 278,
    556, 556, 556, 556, 556, 556, 556, 556, 556, 556, 278, 278, 584, 584, 584, 556,
    1015, 667, 667, 722, 722, 667, 611, 778, 722, 278, 500, 667, 556, 833, 722, 778,
    667, 778, 722, 667, 611, 722, 667, 944, 667, 667, 611, 278, 278, 278, 469, 556,
    333, 556, 556, 500, 556, 556, 278, 556, 556, 222, 222, 500, 222, 833, 556, 556,
    556, 556, 333, 500, 278, 556, 500, 722, 500, 500, 500,
];

/// Larghezza in millimetri; le vocali accentate sono larghe 556 come quelle semplici.
fn larghezza(testo: &str, corpo: f64) -> f64 {
    let millesimi: u32 = testo
        .chars()
        .map(|c| {
            let i = (c as usize).wrapping_sub(32);
            HELVETICA.get(i).copied().unwrap_or(556) as u32
        })
        .sum();
    millesimi as f64 / 1000.0 * corpo / PT
}

/// Stringa PDF in WinAnsi: fuori dall'ASCII si usa la forma ottale.
fn stringa(testo: &str) -> String {
    let mut s = String::from("(");
    for c in testo.chars() {
        match c {
            '(' | ')' | '\\' => {
                s.push('\\');
                s.push(c);
            }
            ' '..='~' => s.push(c),
            '\u{a0}'..='\u{ff}' => write!(s, "\\{:03o}", c as u32).unwrap(),
            _ => s.push('?'),
        }
    }
    s.push(')');
    s
}

struct Pagina(String);

impl Pagina {
    /// `font`: 1 = Helvetica, 2 = Helvetica-Bold. `y` è la linea di base.
    fn testo(&mut self, font: u8, corpo: f64, x: f64, y: f64, testo: &str) {
        let (x, y, s) = (x * PT, (ALTEZZA - y) * PT, stringa(testo));
        writeln!(self.0, "BT /F{font} {corpo:.2} Tf {x:.2} {y:.2} Td {s} Tj ET").unwrap();
    }

    fn linea(&mut self, x1: f64, y1: f64, x2: f64, y2: f64) {
        let (a, b, c, d) = (x1 * PT, (ALTEZZA - y1) * PT, x2 * PT, (ALTEZZA - y2) * PT);
        writeln!(self.0, "{a:.2} {b:.2} m {c:.2} {d:.2} l S").unwrap();
    }

    /// `op`: "f" riempie, "S" disegna il contorno.
    fn rettangolo(&mut self, x: f64, y: f64, l: f64, h: f64, op: &str) {
        let (x, y, l, h) = (x * PT, (ALTEZZA - y - h) * PT, l * PT, h * PT);
        writeln!(self.0, "{x:.2} {y:.2} {l:.2} {h:.2} re {op}").unwrap();
    }

    fn stile(&mut self, operatori: &str) {
        self.0.push_str(operatori);
        self.0.push('\n');
    }

    /// Un'etichetta e la riga su cui scrivere, da `x` a `fine`.
    fn campo(&mut self, x: f64, fine: f64, etichetta: &str) {
        self.testo(1, 13.0, x, 17.0, etichetta);
        self.linea(x + larghezza(etichetta, 13.0) + 2.0, 17.6, fine, 17.6);
    }

    fn cartella(
        &mut self,
        g: &Griglia,
        (x, y): (f64, f64),
        numero: usize,
        cartella: &Cartella,
        l: Lingua,
    ) {
        let (destra, cella_l, cella_h) = (x + g.larga(), g.cella_l, g.cella_h);
        self.testo(2, 9.0, x, y + 3.6, "B I N G O");
        let etichetta = t(Testo::CartellaNumero, l).replace("{}", &numero.to_string());
        self.testo(1, 9.0, destra - larghezza(&etichetta, 9.0), y + 3.6, &etichetta);

        let y = y + TESTATA;
        for (r, riga) in cartella.iter().enumerate() {
            for (c, &n) in riga.iter().enumerate() {
                let (cx, cy) = (x + c as f64 * cella_l, y + r as f64 * cella_h);
                if n == 0 {
                    self.stile("0.9 g");
                    self.rettangolo(cx, cy, cella_l, cella_h, "f");
                    self.stile("0 g");
                } else {
                    // Le cifre sono larghe uguali anche in grassetto.
                    let s = n.to_string();
                    let alta = 0.718 * g.corpo / PT;
                    let tx = cx + (cella_l - larghezza(&s, g.corpo)) / 2.0;
                    self.testo(2, g.corpo, tx, cy + (cella_h + alta) / 2.0, &s);
                }
            }
        }
        let h = cella_h * 3.0;
        self.stile("0.7 w 0.35 G");
        for c in 1..9 {
            let xc = x + c as f64 * cella_l;
            self.linea(xc, y, xc, y + h);
        }
        for r in 1..3 {
            let yr = y + r as f64 * cella_h;
            self.linea(x, yr, destra, yr);
        }
        self.stile("1.7 w 0 G");
        self.rettangolo(x, y, destra - x, h, "S");
        if g.spunte > 0.0 {
            self.stile("0.9 w");
            for r in 0..3 {
                let ys = y + r as f64 * cella_h + (cella_h - SPUNTA) / 2.0;
                self.rettangolo(destra + STACCO_SPUNTA, ys, SPUNTA, SPUNTA, "S");
            }
        }
    }
}

fn pagina(indice: usize, foglio: &Foglio, spunte: bool, l: Lingua) -> String {
    let mut p = Pagina(String::new());
    p.stile("0 g 0 G 0.7 w");
    p.campo(SINISTRA, 132.0, t(Testo::Nome, l));
    p.campo(140.0, DESTRA, t(Testo::Data, l));
    let g = Griglia::per(foglio.len(), spunte);
    let righe = foglio.len().div_ceil(g.colonne);
    // Le linee per ritagliare, a metà dello spazio tra le cartelle.
    p.stile("0.7 w 0.6 G [3 2] 0 d");
    for r in 1..righe {
        let y = PRIMA_CARTELLA + r as f64 * g.passo - (g.passo - g.alta()) / 2.0;
        p.linea(SINISTRA, y, DESTRA, y);
    }
    if g.colonne > 1 {
        let x = (SINISTRA + DESTRA) / 2.0;
        let fondo = PRIMA_CARTELLA + (righe - 1) as f64 * g.passo + g.alta();
        p.linea(x, PRIMA_CARTELLA, x, fondo);
    }
    p.stile("0 G [] 0 d");
    for (i, c) in foglio.iter().enumerate() {
        p.cartella(&g, g.angolo(i), indice * foglio.len() + i + 1, c, l);
    }
    p.0
}

/// Il PDF dei fogli, con le scritte nella lingua `l`. Con `spunte` ogni riga ha accanto una
/// casella, da segnare quando ha già vinto.
pub fn crea(fogli: &[Foglio], spunte: bool, l: Lingua) -> Vec<u8> {
    let figli: String = (0..fogli.len()).map(|i| format!("{} 0 R ", 5 + i * 2)).collect();
    let font = |nome| {
        format!("<< /Type /Font /Subtype /Type1 /BaseFont /{nome} /Encoding /WinAnsiEncoding >>")
    };
    let mut oggetti = vec![
        "<< /Type /Catalog /Pages 2 0 R /ViewerPreferences << /PrintScaling /None /Duplex /Simplex >> >>".to_string(),
        format!("<< /Type /Pages /Count {} /Kids [{figli}] >>", fogli.len()),
        font("Helvetica"),
        font("Helvetica-Bold"),
    ];
    for (i, f) in fogli.iter().enumerate() {
        oggetti.push(format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595.28 841.89] \
             /Resources << /Font << /F1 3 0 R /F2 4 0 R >> >> /Contents {} 0 R >>",
            6 + i * 2
        ));
        let s = pagina(i, f, spunte, l);
        oggetti.push(format!("<< /Length {} >>\nstream\n{s}\nendstream", s.len()));
    }

    let mut out = String::from("%PDF-1.7\n");
    let mut xref = String::from("0000000000 65535 f \n");
    for (i, o) in oggetti.iter().enumerate() {
        writeln!(xref, "{:010} 00000 n ", out.len()).unwrap();
        write!(out, "{} 0 obj\n{o}\nendobj\n", i + 1).unwrap();
    }
    let (inizio, n) = (out.len(), oggetti.len() + 1);
    write!(
        out,
        "xref\n0 {n}\n{xref}trailer\n<< /Size {n} /Root 1 0 R >>\nstartxref\n{inizio}\n%%EOF\n"
    )
    .unwrap();
    out.into_bytes()
}

#[cfg(test)]
mod prove {
    use super::*;

    #[test]
    fn indice_del_pdf_corretto() {
        for l in rustbox::TUTTE {
            let fogli = crate::genera(3, 6, crate::Numeri::Serie, 1);
            let pdf = String::from_utf8(crea(&fogli, true, l)).unwrap();
            assert!(pdf.is_ascii() && !pdf.contains('?'));
            assert_eq!(pdf.matches("/Type /Page ").count(), 3);
            let coda = &pdf[pdf.rfind("xref\n0 ").unwrap()..];
            let voci: Vec<_> = coda.lines().skip(3).take_while(|r| r.ends_with("n ")).collect();
            assert_eq!(voci.len(), 10);
            for (i, riga) in voci.iter().enumerate() {
                let pos: usize = riga[..10].parse().unwrap();
                assert!(pdf[pos..].starts_with(&format!("{} 0 obj", i + 1)));
            }
        }
    }

    #[test]
    fn le_cartelle_stanno_nel_foglio() {
        for (n, spunte) in crate::PER_FOGLIO.into_iter().flat_map(|n| [(n, false), (n, true)]) {
            let g = Griglia::per(n, spunte);
            let (x, y) = g.angolo(n - 1);
            assert!(x + g.larga() + g.spunte <= DESTRA + 1e-9, "{n}");
            assert!(y + g.alta() <= PRIMA_CARTELLA + SPAZIO + 1e-9, "{n}");
            assert!(g.passo - g.alta() >= DISTACCO - 1e-9, "{n}");
            assert!(larghezza("88", g.corpo) < g.cella_l * 0.85, "{n}");
            assert!(SPUNTA < g.cella_h * 0.8, "{n}");
        }
    }

    #[test]
    fn una_casella_per_riga_solo_se_richiesta() {
        let fogli = crate::genera(2, 4, crate::Numeri::Serie, 1);
        let contorni = |spunte| {
            let pdf = String::from_utf8(crea(&fogli, spunte, Lingua::It)).unwrap();
            pdf.matches(" re S").count()
        };
        // Il contorno di ogni cartella, più le tre caselle.
        assert_eq!((contorni(false), contorni(true)), (8, 8 + 8 * 3));
    }

    #[test]
    fn testi_accentati() {
        assert_eq!(stringa("Cartón (1)"), "(Cart\\363n \\(1\\))");
        let mm = larghezza("Cartella n. 36", 9.0);
        assert!((mm - 5947.0 / 1000.0 * 9.0 / PT).abs() < 1e-9);
    }
}
