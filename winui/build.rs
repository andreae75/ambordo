//! Mette l'icona dentro il programma. `ambordo.ico` è ricavata da `../data/ambordo.svg`
//! (16–256 pixel). Scrive direttamente un oggetto COFF con la sezione .rsrc: così si
//! compila anche senza rc.exe o windres.

use std::{env, fs, path::Path};

fn u16le(v: &mut Vec<u8>, n: usize) {
    v.extend((n as u16).to_le_bytes());
}
fn u32le(v: &mut Vec<u8>, n: usize) {
    v.extend((n as u32).to_le_bytes());
}

/// Directory di risorse: `entries` = (id, offset, è una sottodirectory).
fn dir(v: &mut Vec<u8>, entries: &[(usize, usize, bool)]) {
    v.extend([0; 12]);
    u16le(v, 0);
    u16le(v, entries.len());
    for &(id, off, sub) in entries {
        u32le(v, id);
        u32le(v, off | if sub { 0x8000_0000 } else { 0 });
    }
}

fn coff_with_icon(ico: &[u8]) -> Vec<u8> {
    let rd32 = |o: usize| u32::from_le_bytes(ico[o..o + 4].try_into().unwrap()) as usize;
    let n = u16::from_le_bytes([ico[4], ico[5]]) as usize;

    // Blob: le n immagini, poi il gruppo che le elenca.
    let mut blobs: Vec<Vec<u8>> = Vec::new();
    let mut group = ico[..6].to_vec();
    for i in 0..n {
        let e = 6 + i * 16;
        let (size, off) = (rd32(e + 8), rd32(e + 12));
        blobs.push(ico[off..off + size].to_vec());
        group.extend(&ico[e..e + 12]);
        u16le(&mut group, i + 1);
    }
    blobs.push(group);

    let icons_dir = 32;
    let group_dir = icons_dir + 16 + 8 * n;
    let langs = group_dir + 24;
    let data = langs + 24 * (n + 1);
    let mut blob_off = data + 16 * (n + 1);

    let mut rsrc = Vec::new();
    dir(&mut rsrc, &[(3, icons_dir, true), (14, group_dir, true)]);
    let icons: Vec<_> = (0..n).map(|i| (i + 1, langs + 24 * i, true)).collect();
    dir(&mut rsrc, &icons);
    dir(&mut rsrc, &[(1, langs + 24 * n, true)]);
    for i in 0..=n {
        dir(&mut rsrc, &[(1033, data + 16 * i, false)]);
    }
    for b in &blobs {
        u32le(&mut rsrc, blob_off);
        u32le(&mut rsrc, b.len());
        rsrc.extend([0; 8]);
        blob_off += b.len().next_multiple_of(8);
    }
    for b in &blobs {
        rsrc.extend(b);
        rsrc.resize(rsrc.len() + b.len().next_multiple_of(8) - b.len(), 0);
    }

    let relocs = 60 + rsrc.len();
    let mut o = Vec::new();
    // Intestazione COFF x86-64
    u16le(&mut o, 0x8664);
    u16le(&mut o, 1);
    u32le(&mut o, 0);
    u32le(&mut o, relocs + 10 * (n + 1));
    u32le(&mut o, 1);
    u32le(&mut o, 0);
    // Sezione .rsrc
    o.extend(b".rsrc\0\0\0");
    u32le(&mut o, 0);
    u32le(&mut o, 0);
    u32le(&mut o, rsrc.len());
    u32le(&mut o, 60);
    u32le(&mut o, relocs);
    u32le(&mut o, 0);
    u16le(&mut o, n + 1);
    u16le(&mut o, 0);
    u32le(&mut o, 0x4030_0040);
    o.extend(rsrc);
    // Rilocazioni IMAGE_REL_AMD64_ADDR32NB sugli indirizzi dei blob
    for i in 0..=n {
        u32le(&mut o, data + 16 * i);
        u32le(&mut o, 0);
        u16le(&mut o, 3);
    }
    // Simbolo della sezione e tabella delle stringhe vuota
    o.extend(b".rsrc\0\0\0");
    u32le(&mut o, 0);
    u16le(&mut o, 1);
    u16le(&mut o, 0);
    o.extend([3, 0]);
    u32le(&mut o, 4);
    o
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=ambordo.ico");
    let is = |k: &str, v: &str| env::var(k).is_ok_and(|x| x == v);
    if is("CARGO_CFG_TARGET_OS", "windows") && is("CARGO_CFG_TARGET_ARCH", "x86_64") {
        let ico = fs::read("ambordo.ico").expect("manca ambordo.ico");
        let out = Path::new(&env::var("OUT_DIR").unwrap()).join("icona.o");
        fs::write(&out, coff_with_icon(&ico)).unwrap();
        println!("cargo:rustc-link-arg-bins={}", out.display());
    }
}
