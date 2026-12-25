//! Le impostazioni in `ambordo/impostazioni.ini`, gruppo `[Ambordo]`:
//!
//! - `fogli`: quanti fogli proporre (predefinito 6);
//! - `per_foglio`: quante cartelle per foglio, una di `PER_FOGLIO` (predefinito 6);
//! - `numeri`: `serie` (predefinito) o `caso`, vedi `Numeri`;
//! - `spunte`: se mettere accanto a ogni riga una casella da spuntare (predefinito no);
//! - `apri`: se aprire il PDF appena creato (predefinito sì);
//! - `cartella`: dove si è salvato l'ultima volta.

use std::io;
use std::path::PathBuf;

use rustbox::impostazioni::Ini;

use crate::{MAX_FOGLI, Numeri, PER_FOGLIO};

#[derive(Clone, PartialEq, Debug)]
pub struct Impostazioni {
    pub fogli: usize,
    pub per_foglio: usize,
    pub numeri: Numeri,
    pub spunte: bool,
    pub apri: bool,
    pub cartella: Option<PathBuf>,
}

impl Impostazioni {
    pub fn leggi() -> Self {
        Self::da_ini(&Ini::di("ambordo", "Ambordo"))
    }

    /// Rilegge il file e cambia solo le sue righe, come fa Plancia.
    pub fn salva(&self) -> io::Result<()> {
        let mut ini = Ini::di("ambordo", "Ambordo");
        self.in_ini(&mut ini);
        ini.salva()
    }

    fn da_ini(ini: &Ini) -> Self {
        Impostazioni {
            fogli: ini
                .leggi("fogli")
                .and_then(|f| f.parse().ok())
                .filter(|f| (1..=MAX_FOGLI).contains(f))
                .unwrap_or(6),
            per_foglio: ini
                .leggi("per_foglio")
                .and_then(|n| n.parse().ok())
                .filter(|n| PER_FOGLIO.contains(n))
                .unwrap_or(6),
            numeri: match ini.leggi("numeri") {
                Some("caso") => Numeri::Caso,
                _ => Numeri::Serie,
            },
            spunte: ini.sì_o_no("spunte", false),
            apri: ini.sì_o_no("apri", true),
            cartella: ini
                .leggi("cartella")
                .filter(|c| !c.is_empty())
                .map(PathBuf::from),
        }
    }

    fn in_ini(&self, ini: &mut Ini) {
        ini.scrivi("fogli", &self.fogli.to_string());
        ini.scrivi("per_foglio", &self.per_foglio.to_string());
        let numeri = match self.numeri {
            Numeri::Serie => "serie",
            Numeri::Caso => "caso",
        };
        ini.scrivi("numeri", numeri);
        ini.scrivi_sì_o_no("spunte", self.spunte);
        ini.scrivi_sì_o_no("apri", self.apri);
        if let Some(c) = &self.cartella {
            ini.scrivi("cartella", &c.display().to_string());
        }
    }
}

#[cfg(test)]
mod prove {
    use super::*;

    #[test]
    fn predefinite_e_andata_e_ritorno() {
        let mut ini = Ini::da_file("/non/esiste/impostazioni.ini", "Ambordo");
        let base = Impostazioni::da_ini(&ini);
        assert_eq!((base.fogli, base.apri, base.cartella), (6, true, None));
        assert_eq!((base.per_foglio, base.numeri, base.spunte), (6, Numeri::Serie, false));

        let mie = Impostazioni {
            fogli: 20,
            per_foglio: 12,
            numeri: Numeri::Caso,
            spunte: true,
            apri: false,
            cartella: Some("/tmp/festa".into()),
        };
        mie.in_ini(&mut ini);
        assert_eq!(Impostazioni::da_ini(&ini), mie);

        ini.scrivi("fogli", "100000");
        ini.scrivi("per_foglio", "7");
        let corrette = Impostazioni::da_ini(&ini);
        assert_eq!((corrette.fogli, corrette.per_foglio), (6, 6));
    }
}
