//! Generazione delle cartelle. Una serie sono 6 cartelle che insieme hanno tutti i
//! numeri da 1 a 90, una volta sola: ogni cartella ne ha 15.

use std::collections::HashSet;

/// 3 righe per 9 colonne; 0 = casella vuota.
pub type Cartella = [[u8; 9]; 3];
pub type Foglio = Vec<Cartella>;

/// Quante cartelle si possono mettere in un foglio.
pub const PER_FOGLIO: [usize; 9] = [1, 2, 3, 4, 5, 6, 8, 10, 12];

/// Come si scelgono i numeri di un foglio.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Numeri {
    /// A serie: fino a 6 cartelle nessun numero si ripete nel foglio, e con 6 ci sono
    /// tutti. Oltre le 6 comincia un'altra serie.
    Serie,
    /// Ogni cartella per conto suo: nel foglio i numeri si possono ripetere.
    Caso,
}

/// Generatore SplitMix64: piccolo e riproducibile a partire dal seme.
pub struct Rng(pub u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) % n as u64) as usize
    }

    fn shuffle<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            v.swap(i, self.below(i + 1));
        }
    }
}

/// Numeri della colonna: 1-9, 10-19, ... 70-79, 80-90.
fn colonna(c: usize) -> Vec<u8> {
    let c = c as u8;
    let primo = if c == 0 { 1 } else { c * 10 };
    let ultimo = if c == 8 { 90 } else { c * 10 + 9 };
    (primo..=ultimo).collect()
}

/// Quanti numeri (da 1 a 3) ha ogni cartella in ogni colonna, 15 in tutto.
fn conteggi(rng: &mut Rng) -> [[usize; 9]; 6] {
    'riprova: loop {
        let mut m = [[1; 9]; 6];
        let mut mancano = [6usize; 6];
        for c in 0..9 {
            for _ in 6..colonna(c).len() {
                let mut scelte = Vec::new();
                for i in 0..6 {
                    if m[i][c] < 3 {
                        scelte.extend(std::iter::repeat(i).take(mancano[i]));
                    }
                }
                if scelte.is_empty() {
                    continue 'riprova;
                }
                let i = scelte[rng.below(scelte.len())];
                m[i][c] += 1;
                mancano[i] -= 1;
            }
        }
        return m;
    }
}

fn serie(rng: &mut Rng) -> [Cartella; 6] {
    let conteggi = conteggi(rng);
    let mut mazzi: Vec<Vec<u8>> = (0..9)
        .map(|c| {
            let mut v = colonna(c);
            rng.shuffle(&mut v);
            v
        })
        .collect();

    let mut serie = [[[0; 9]; 3]; 6];
    for (cartella, conta) in serie.iter_mut().zip(&conteggi) {
        // Prima le colonne più piene, sempre nelle righe più vuote:
        // così ogni riga arriva esattamente a 5 numeri.
        let mut colonne: Vec<usize> = (0..9).collect();
        rng.shuffle(&mut colonne);
        colonne.sort_by_key(|&c| std::cmp::Reverse(conta[c]));
        let mut piene = [0; 3];
        for c in colonne {
            let mut righe = [0, 1, 2];
            rng.shuffle(&mut righe);
            righe.sort_by_key(|&r| piene[r]);
            let righe = &mut righe[..conta[c]];
            righe.sort_unstable();
            let resto = mazzi[c].len() - conta[c];
            let mut numeri = mazzi[c].split_off(resto);
            numeri.sort_unstable();
            for (&mut r, n) in righe.iter_mut().zip(numeri) {
                cartella[r][c] = n;
                piene[r] += 1;
            }
        }
    }
    serie
}

fn foglio(per_foglio: usize, numeri: Numeri, rng: &mut Rng) -> Foglio {
    let mut foglio = Foglio::new();
    while foglio.len() < per_foglio {
        let s = serie(rng);
        match numeri {
            Numeri::Serie => foglio.extend(s),
            // Una sola per serie: così ogni cartella è indipendente dalle altre.
            Numeri::Caso => foglio.push(s[rng.below(6)]),
        }
    }
    foglio.truncate(per_foglio);
    foglio
}

/// Genera `n` fogli senza cartelle ripetute.
pub fn genera(n: usize, per_foglio: usize, numeri: Numeri, seme: u64) -> Vec<Foglio> {
    let mut rng = Rng(seme);
    let mut viste = HashSet::new();
    let mut fogli = Vec::with_capacity(n);
    while fogli.len() < n {
        let f = foglio(per_foglio, numeri, &mut rng);
        let nuove: HashSet<Cartella> = f.iter().copied().collect();
        if nuove.len() == f.len() && viste.is_disjoint(&nuove) {
            viste.extend(nuove);
            fogli.push(f);
        }
    }
    fogli
}

#[cfg(test)]
mod prove {
    use super::*;

    /// Quante volte c'è ogni numero nel foglio.
    fn volte(f: &Foglio) -> [usize; 91] {
        let mut v = [0; 91];
        for &n in f.iter().flatten().flatten() {
            v[n as usize] += 1;
        }
        v[0] = 0;
        v
    }

    #[test]
    fn ogni_cartella_rispetta_le_regole() {
        for numeri in [Numeri::Serie, Numeri::Caso] {
            for per_foglio in PER_FOGLIO {
                let fogli = genera(100, per_foglio, numeri, 42);
                assert!(fogli.iter().all(|f| f.len() == per_foglio));
                let uniche: HashSet<_> = fogli.iter().flatten().collect();
                assert_eq!(uniche.len(), 100 * per_foglio);
                for cartella in uniche {
                    for riga in cartella {
                        assert_eq!(riga.iter().filter(|&&n| n > 0).count(), 5);
                    }
                    for c in 0..9 {
                        let v: Vec<u8> =
                            cartella.iter().map(|r| r[c]).filter(|&n| n > 0).collect();
                        assert!(!v.is_empty() && v.windows(2).all(|w| w[0] < w[1]));
                        assert!(v.iter().all(|n| colonna(c).contains(n)));
                    }
                }
            }
        }
    }

    #[test]
    fn numeri_del_foglio() {
        for per_foglio in PER_FOGLIO {
            for f in genera(50, per_foglio, Numeri::Serie, 3) {
                let v = volte(&f);
                assert!(v.iter().all(|&n| n <= per_foglio.div_ceil(6)));
                if per_foglio >= 6 {
                    assert!(v[1..].iter().all(|&n| n >= 1));
                }
            }
        }
        // A caso, con 6 cartelle, qualche numero si ripete.
        let ripetuti = genera(50, 6, Numeri::Caso, 3)
            .iter()
            .filter(|f| volte(f).iter().any(|&n| n > 1))
            .count();
        assert_eq!(ripetuti, 50);
    }

    #[test]
    fn stesso_seme_stesse_cartelle() {
        assert_eq!(genera(3, 6, Numeri::Serie, 7), genera(3, 6, Numeri::Serie, 7));
        assert_ne!(genera(3, 6, Numeri::Serie, 7), genera(3, 6, Numeri::Serie, 8));
    }
}
