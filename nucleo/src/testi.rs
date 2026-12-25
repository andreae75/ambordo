//! I testi di Ambordo nelle sei lingue di Rustbox: italiano, inglese, tedesco,
//! spagnolo, francese, portoghese. `{}` è un valore da inserire.

use rustbox::Lingua;

macro_rules! testi {
    ($($nome:ident => [$it:expr, $en:expr, $de:expr, $es:expr, $fr:expr, $pt:expr $(,)?],)*) => {
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        pub enum Testo { $($nome,)* }

        #[cfg(test)]
        const TUTTI: &[Testo] = &[$(Testo::$nome,)*];

        /// Il testo nella lingua `l`.
        pub fn t(testo: Testo, l: Lingua) -> &'static str {
            let tutte: [&'static str; 6] = match testo { $(Testo::$nome => [$it, $en, $de, $es, $fr, $pt],)* };
            tutte[match l {
                Lingua::It => 0,
                Lingua::En => 1,
                Lingua::De => 2,
                Lingua::Es => 3,
                Lingua::Fr => 4,
                Lingua::Pt => 5,
            }]
        }
    };
}

testi! {
    // Sul foglio
    Nome => ["Nome", "Name", "Name", "Nombre", "Nom", "Nome"],
    Data => ["Data", "Date", "Datum", "Fecha", "Date", "Data"],
    CartellaNumero => ["Cartella n. {}", "Card no. {}", "Karte Nr. {}", "Cartón n. {}", "Carton n. {}", "Cartão n. {}"],

    // Nella finestra
    Sottotitolo => [
        "Fogli A4 di cartelle per la tombola, pronti da stampare",
        "A4 sheets of bingo cards, ready to print",
        "A4-Blätter mit Bingokarten, fertig zum Drucken",
        "Hojas A4 de cartones de bingo, listas para imprimir",
        "Feuilles A4 de cartons de loto, prêtes à imprimer",
        "Folhas A4 de cartões de bingo, prontas a imprimir",
    ],
    QuantiFogli => [
        "Quanti fogli",
        "Number of sheets",
        "Anzahl der Blätter",
        "Número de hojas",
        "Nombre de feuilles",
        "Número de folhas",
    ],
    TotaleCartelle => [
        "{} cartelle in tutto",
        "{} cards in all",
        "Insgesamt {} Karten",
        "{} cartones en total",
        "{} cartons en tout",
        "{} cartões no total",
    ],
    PerFoglio => [
        "Cartelle per foglio",
        "Cards per sheet",
        "Karten pro Blatt",
        "Cartones por hoja",
        "Cartons par feuille",
        "Cartões por folha",
    ],
    PerFoglioSpiegazione => [
        "Fino a 6 in una colonna, di più in due",
        "Up to 6 in one column, more in two",
        "Bis 6 in einer Spalte, mehr in zwei",
        "Hasta 6 en una columna, más en dos",
        "Jusqu'à 6 sur une colonne, au-delà sur deux",
        "Até 6 numa coluna, mais em duas",
    ],
    Numeri => ["Numeri", "Numbers", "Zahlen", "Números", "Numéros", "Números"],
    NumeriSerie => [
        "Serie completa",
        "Complete set",
        "Vollständige Serie",
        "Serie completa",
        "Série complète",
        "Série completa",
    ],
    NumeriCaso => [
        "A caso, con ripetizioni",
        "Random, with repeats",
        "Zufällig, mit Wiederholungen",
        "Al azar, con repeticiones",
        "Au hasard, avec répétitions",
        "Ao acaso, com repetições",
    ],
    SeriePoche => [
        "Nessun numero ripetuto nel foglio. Per averli tutti servono almeno 6 cartelle.",
        "No number repeats on the sheet. You need at least 6 cards to get them all.",
        "Keine Zahl kommt auf dem Blatt doppelt vor. Für alle Zahlen braucht es mindestens 6 Karten.",
        "Ningún número se repite en la hoja. Para tenerlos todos hacen falta al menos 6 cartones.",
        "Aucun numéro répété sur la feuille. Pour les avoir tous, il faut au moins 6 cartons.",
        "Nenhum número se repete na folha. Para os ter todos são precisos pelo menos 6 cartões.",
    ],
    SerieGiusta => [
        "Ogni foglio ha tutti i numeri da 1 a 90, una volta sola.",
        "Each sheet has every number from 1 to 90, exactly once.",
        "Jedes Blatt enthält alle Zahlen von 1 bis 90 genau einmal.",
        "Cada hoja tiene todos los números del 1 al 90, una sola vez.",
        "Chaque feuille contient tous les numéros de 1 à 90, une seule fois.",
        "Cada folha tem todos os números de 1 a 90, uma só vez.",
    ],
    SerieTante => [
        "Ogni foglio ha tutti i numeri da 1 a 90, ciascuno al massimo due volte.",
        "Each sheet has every number from 1 to 90, each at most twice.",
        "Jedes Blatt enthält alle Zahlen von 1 bis 90, jede höchstens zweimal.",
        "Cada hoja tiene todos los números del 1 al 90, cada uno dos veces como máximo.",
        "Chaque feuille contient tous les numéros de 1 à 90, chacun deux fois au plus.",
        "Cada folha tem todos os números de 1 a 90, cada um no máximo duas vezes.",
    ],
    CasoSpiegazione => [
        "Ogni cartella è a sé: nel foglio i numeri si possono ripetere e qualcuno può mancare.",
        "Each card is independent: numbers can repeat on the sheet and some may be missing.",
        "Jede Karte ist unabhängig: Zahlen können sich auf dem Blatt wiederholen, manche können fehlen.",
        "Cada cartón es independiente: en la hoja los números pueden repetirse y alguno puede faltar.",
        "Chaque carton est indépendant : sur la feuille, des numéros peuvent se répéter ou manquer.",
        "Cada cartão é independente: na folha os números podem repetir-se e algum pode faltar.",
    ],
    Spunte => [
        "Ogni riga vince una volta sola",
        "Each row wins only once",
        "Jede Reihe gewinnt nur einmal",
        "Cada fila gana una sola vez",
        "Chaque ligne ne gagne qu'une fois",
        "Cada linha ganha uma só vez",
    ],
    SpunteSpiegazione => [
        "Accanto a ogni riga c'è una casella da spuntare quando vince: poi vale solo per la tombola.",
        "Each row has a box to tick when it wins: after that it only counts for the full house.",
        "Neben jeder Reihe steht ein Kästchen zum Abhaken, wenn sie gewinnt: Danach zählt sie nur noch für die volle Karte.",
        "Junto a cada fila hay una casilla para marcar cuando gana: después solo vale para el bingo.",
        "À côté de chaque ligne, une case à cocher quand elle gagne : ensuite, elle ne compte que pour le carton plein.",
        "Ao lado de cada linha há uma caixa para assinalar quando ganha: depois só conta para o cartão cheio.",
    ],
    ApriDopo => [
        "Apri il PDF appena creato",
        "Open the PDF when it's ready",
        "PDF nach dem Erstellen öffnen",
        "Abrir el PDF al crearlo",
        "Ouvrir le PDF une fois créé",
        "Abrir o PDF depois de criado",
    ],
    Si => ["Sì", "Yes", "Ja", "Sí", "Oui", "Sim"],
    No => ["No", "No", "Nein", "No", "Non", "Não"],
    CreaPdf => ["Crea il PDF…", "Create PDF…", "PDF erstellen…", "Crear el PDF…", "Créer le PDF…", "Criar o PDF…"],
    Creato => [
        "PDF creato: {}",
        "PDF created: {}",
        "PDF erstellt: {}",
        "PDF creado: {}",
        "PDF créé : {}",
        "PDF criado: {}",
    ],
    Consiglio => [
        "Stampa in verticale, solo fronte, al 100%.",
        "Print in portrait, single-sided, at 100%.",
        "Im Hochformat, einseitig und mit 100 % drucken.",
        "Imprime en vertical, a una cara y al 100 %.",
        "Imprimez en portrait, recto seul, à 100 %.",
        "Imprime na vertical, só frente, a 100%.",
    ],
    Apri => ["Apri", "Open", "Öffnen", "Abrir", "Ouvrir", "Abrir"],
    Impostazioni => ["Impostazioni", "Settings", "Einstellungen", "Ajustes", "Réglages", "Definições"],
    SenzaPlancia => [
        "Plancia non è nella cartella di Ambordo.",
        "Plancia isn't in Ambordo's folder.",
        "Plancia liegt nicht im Ordner von Ambordo.",
        "Plancia no está en la carpeta de Ambordo.",
        "Plancia n'est pas dans le dossier d'Ambordo.",
        "O Plancia não está na pasta do Ambordo.",
    ],

    // Errori
    NonSalvato => [
        "Non riesco a salvare il PDF: {}",
        "Couldn't save the PDF: {}",
        "Das PDF konnte nicht gespeichert werden: {}",
        "No se pudo guardar el PDF: {}",
        "Impossible d'enregistrer le PDF : {}",
        "Não foi possível guardar o PDF: {}",
    ],
    NonAperto => [
        "Non riesco ad aprire il PDF: {}",
        "Couldn't open the PDF: {}",
        "Das PDF konnte nicht geöffnet werden: {}",
        "No se pudo abrir el PDF: {}",
        "Impossible d'ouvrir le PDF : {}",
        "Não foi possível abrir o PDF: {}",
    ],

    // Il comando
    Aiuto => [
        "\
Uso: ambordo-cli [FOGLI] [opzioni]

  FOGLI              quanti fogli creare, da 1 a 500 (predefinito: 6)
  -o, --output FILE  dove salvare il PDF (predefinito: ambordo.pdf)
  -p, --per-foglio N cartelle per foglio: 1-6, 8, 10 o 12 (predefinito: 6)
  -c, --a-caso       numeri a caso, che nel foglio si possono ripetere
  -r, --spunte       una casella accanto a ogni riga, da spuntare quando vince
  -s, --seme N       lo stesso numero ricrea le stesse cartelle
  -a, --apri         apre il PDF appena creato
  -h, --help         mostra questo aiuto",
        "\
Usage: ambordo-cli [SHEETS] [options]

  SHEETS             how many sheets to create, 1 to 500 (default: 6)
  -o, --output FILE  where to save the PDF (default: ambordo.pdf)
  -p, --per-foglio N cards per sheet: 1-6, 8, 10 or 12 (default: 6)
  -c, --a-caso       random numbers, which can repeat on a sheet
  -r, --spunte       a box next to each row, to tick when it wins
  -s, --seme N       the same number creates the same cards again
  -a, --apri         open the PDF when it's ready
  -h, --help         show this help",
        "\
Aufruf: ambordo-cli [BLÄTTER] [Optionen]

  BLÄTTER            Anzahl der Blätter, 1 bis 500 (Standard: 6)
  -o, --output DATEI Speicherort des PDFs (Standard: ambordo.pdf)
  -p, --per-foglio N Karten pro Blatt: 1-6, 8, 10 oder 12 (Standard: 6)
  -c, --a-caso       zufällige Zahlen, die sich auf dem Blatt wiederholen können
  -r, --spunte       ein Kästchen neben jeder Reihe, zum Abhaken beim Gewinn
  -s, --seme N       dieselbe Zahl erzeugt wieder dieselben Karten
  -a, --apri         PDF nach dem Erstellen öffnen
  -h, --help         diese Hilfe anzeigen",
        "\
Uso: ambordo-cli [HOJAS] [opciones]

  HOJAS              cuántas hojas crear, de 1 a 500 (por defecto: 6)
  -o, --output ARCH  dónde guardar el PDF (por defecto: ambordo.pdf)
  -p, --per-foglio N cartones por hoja: 1-6, 8, 10 o 12 (por defecto: 6)
  -c, --a-caso       números al azar, que pueden repetirse en la hoja
  -r, --spunte       una casilla junto a cada fila, para marcar cuando gana
  -s, --seme N       el mismo número vuelve a crear los mismos cartones
  -a, --apri         abre el PDF al crearlo
  -h, --help         muestra esta ayuda",
        "\
Utilisation : ambordo-cli [FEUILLES] [options]

  FEUILLES           nombre de feuilles, de 1 à 500 (par défaut : 6)
  -o, --output FICH  où enregistrer le PDF (par défaut : ambordo.pdf)
  -p, --per-foglio N cartons par feuille : 1-6, 8, 10 ou 12 (par défaut : 6)
  -c, --a-caso       numéros au hasard, qui peuvent se répéter sur la feuille
  -r, --spunte       une case à côté de chaque ligne, à cocher quand elle gagne
  -s, --seme N       le même nombre recrée les mêmes cartons
  -a, --apri         ouvre le PDF une fois créé
  -h, --help         affiche cette aide",
        "\
Uso: ambordo-cli [FOLHAS] [opções]

  FOLHAS             quantas folhas criar, de 1 a 500 (predefinição: 6)
  -o, --output FICH  onde guardar o PDF (predefinição: ambordo.pdf)
  -p, --per-foglio N cartões por folha: 1-6, 8, 10 ou 12 (predefinição: 6)
  -c, --a-caso       números ao acaso, que se podem repetir na folha
  -r, --spunte       uma caixa ao lado de cada linha, para assinalar quando ganha
  -s, --seme N       o mesmo número volta a criar os mesmos cartões
  -a, --apri         abre o PDF depois de criado
  -h, --help         mostra esta ajuda",
    ],
    ArgomentoErrato => [
        "Argomento non valido: {}",
        "Invalid argument: {}",
        "Ungültiges Argument: {}",
        "Argumento no válido: {}",
        "Argument non valide : {}",
        "Argumento inválido: {}",
    ],
    Seme => ["Seme: {}", "Seed: {}", "Startwert: {}", "Semilla: {}", "Graine : {}", "Semente: {}"],
}

#[cfg(test)]
mod prove {
    use super::*;

    #[test]
    fn ogni_testo_in_sei_lingue_con_gli_stessi_segnaposto() {
        for testo in TUTTI {
            let segnaposto = t(*testo, Lingua::It).matches("{}").count();
            for l in rustbox::TUTTE {
                assert!(!t(*testo, l).is_empty());
                assert_eq!(t(*testo, l).matches("{}").count(), segnaposto, "{testo:?} {l:?}");
            }
        }
    }
}
