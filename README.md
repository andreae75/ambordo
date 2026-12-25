# Ambordo

<img src="data/ambordo.png" width="96" alt="L'ingranaggio di Rustbox con una cartella e un salvagente con il 90">

Crea fogli A4 di cartelle per la tombola in un PDF pronto da stampare.

Fa parte di [Rustbox](https://github.com/andreae75/rustbox).

- Da 1 a 6 cartelle per foglio, oppure 8, 10 o 12, più piccole, su due colonne.
- I numeri a **serie completa** (con 6 cartelle il foglio ha tutti i numeri da 1 a 90, una
  volta sola) o **a caso** (nel foglio si possono ripetere).
- Se giocate con la regola che **ogni riga vince una volta sola**, accanto a ogni riga c'è
  una casella da spuntare quando ha vinto: poi vale solo per la tombola.
- Nessuna cartella ripetuta nello stesso PDF, fino a 500 fogli.
- Spazio per nome e data in cima a ogni foglio, linee tratteggiate per ritagliare.
- In italiano, inglese, tedesco, spagnolo, francese e portoghese, anche le scritte sul
  foglio: segue la lingua comune di Rustbox, o quella del sistema. Per provarne una al
  volo: `RUSTBOX_LINGUA=de`.

## Com'è fatto

- `nucleo/`: le cartelle, il PDF (scritto senza librerie esterne), le impostazioni, i testi.
- `winui/`: la finestra per Windows, WinUI 3 con `windows-reactor`.
- `cli/`: `ambordo-cli`, il comando da terminale per tutti i sistemi.

Le finestre per Mac e Linux sono ancora da fare: lì per ora c'è `ambordo-cli`.

## Da terminale

```sh
ambordo-cli 20 -o festa.pdf --apri
ambordo-cli 6 --seme 2026
ambordo-cli 10 --per-foglio 4 --a-caso
ambordo-cli 6 --spunte
```

Lo stesso seme, con le stesse opzioni, ricrea le stesse cartelle.

## Le impostazioni

In `impostazioni.ini`, nella cartella `ambordo` dentro quella di configurazione del sistema
(`%APPDATA%` su Windows):

```ini
[Ambordo]
fogli=6      ; quanti fogli proporre, da 1 a 500
per_foglio=6 ; cartelle per foglio: da 1 a 6, 8, 10 o 12
numeri=serie ; serie o caso
spunte=false ; una casella da spuntare accanto a ogni riga
apri=true    ; apre il PDF appena creato
cartella=    ; l'ultima cartella usata
```

## Compilare

```sh
cargo test
cargo build --release -p ambordo-winui   # Windows: Ambordo.exe
cargo build --release -p ambordo-cli
```

`Ambordo.exe` va nella stessa cartella degli altri programmi di Rustbox: il pulsante delle
impostazioni cerca Plancia lì.

Il codice è scritto con l'aiuto dell'IA (Claude). Licenza MIT.
