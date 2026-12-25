//! La finestra: quanti fogli, se aprire il PDF, il pulsante che lo crea e l'ingranaggio
//! che apre Plancia. Il PDF si crea fuori dal thread della finestra.

use std::path::{Path, PathBuf};
use std::time::Duration;

use ambordo_nucleo::{
    Impostazioni, MAX_FOGLI, Numeri, PER_FOGLIO, Testo, apri_file, crea_pdf, genera, lingua,
    seme_casuale,
};
use windows_reactor::*;

#[derive(Clone)]
enum Messaggio {
    Fogli(Option<f64>),
    Piu,
    Meno,
    /// La posizione scelta in `PER_FOGLIO` e in `NUMERI`.
    PerFoglio(Option<usize>),
    Numeri(Option<usize>),
    Spunte(bool),
    ApriDopo(bool),
    Crea,
    /// Il PDF creato (`None` se si è annullato) o l'errore da mostrare.
    Creato(Result<Option<PathBuf>, String>),
    Apri,
    Plancia,
    Pronta,
}

enum Avviso {
    Creato(PathBuf),
    Errore(String),
}

struct Ambordo {
    impostazioni: Impostazioni,
    occupato: bool,
    avviso: Option<Avviso>,
}

const NUMERI: [(Numeri, Testo); 2] = [
    (Numeri::Serie, Testo::NumeriSerie),
    (Numeri::Caso, Testo::NumeriCaso),
];

fn t(testo: Testo) -> &'static str {
    ambordo_nucleo::t(testo, lingua())
}

/// Un testo con il suo valore al posto di `{}`.
fn con(testo: Testo, valore: impl ToString) -> String {
    t(testo).replace("{}", &valore.to_string())
}

fn apri(percorso: &Path) -> Result<(), String> {
    apri_file(percorso).map_err(|e| con(Testo::NonAperto, e))
}

/// Chiede dove salvare e crea il PDF; ricorda le scelte per la prossima volta.
fn crea(mut impostazioni: Impostazioni) -> Result<Option<PathBuf>, String> {
    let mut finestra = rfd::FileDialog::new()
        .add_filter("PDF", &["pdf"])
        .set_file_name("ambordo.pdf");
    if let Some(c) = impostazioni.cartella.as_ref().filter(|c| c.is_dir()) {
        finestra = finestra.set_directory(c);
    }
    let Some(percorso) = finestra.save_file() else {
        return Ok(None);
    };
    let fogli = genera(
        impostazioni.fogli,
        impostazioni.per_foglio,
        impostazioni.numeri,
        seme_casuale(),
    );
    let pdf = crea_pdf(&fogli, impostazioni.spunte, lingua());
    std::fs::write(&percorso, pdf).map_err(|e| con(Testo::NonSalvato, e))?;
    // Se le impostazioni non si salvano il PDF c'è lo stesso: si perde solo la comodità.
    impostazioni.cartella = percorso.parent().map(PathBuf::from);
    let _ = impostazioni.salva();
    Ok(Some(percorso))
}

impl Ambordo {
    fn fogli(&mut self, n: usize) {
        self.impostazioni.fogli = n.clamp(1, MAX_FOGLI);
    }

    fn riga(titolo: &str, spiegazione: String, controllo: View) -> View {
        Border::new()
            .border_thickness(Thickness::new(0.0, 1.0, 0.0, 0.0))
            .border_brush(ThemeBrush::CardStroke)
            .padding(Thickness::new(0.0, 14.0, 0.0, 14.0))
            .content(
                Grid::new()
                    .columns([GridLength::STAR, GridLength::Auto])
                    .column_spacing(16.0)
                    .children((
                        StackPanel::new()
                            .vertical_alignment(VerticalAlignment::Center)
                            .children((
                                TextBlock::new()
                                    .text(titolo)
                                    .text_wrapping(TextWrapping::Wrap),
                                TextBlock::new()
                                    .text(spiegazione)
                                    .font_size(12.0)
                                    .opacity(0.7)
                                    .text_wrapping(TextWrapping::Wrap),
                            )),
                        Border::new()
                            .grid_column(1)
                            .vertical_alignment(VerticalAlignment::Center)
                            .content(controllo),
                    )),
            )
            .into()
    }

    fn intestazione(vista: &mut ViewContext<Self>) -> View {
        Grid::new()
            .columns([GridLength::Auto, GridLength::STAR, GridLength::Auto])
            .column_spacing(16.0)
            .margin(Thickness::new(0.0, 0.0, 0.0, 20.0))
            .children((
                Image::new()
                    .source_data(EncodedImage::new(
                        include_bytes!("../../data/ambordo.png").to_vec(),
                    ))
                    .width(64.0)
                    .height(64.0),
                StackPanel::new()
                    .grid_column(1)
                    .vertical_alignment(VerticalAlignment::Center)
                    .children((
                        TextBlock::new()
                            .text("Ambordo")
                            .font_size(26.0)
                            .font_weight(FontWeight::SEMI_BOLD),
                        TextBlock::new()
                            .text(t(Testo::Sottotitolo))
                            .opacity(0.7)
                            .text_wrapping(TextWrapping::Wrap),
                    )),
                Border::new()
                    .grid_column(2)
                    .vertical_alignment(VerticalAlignment::Center)
                    .content(
                        Button::new()
                            .automation_name(t(Testo::Impostazioni))
                            .on_click(vista.message(Messaggio::Plancia))
                            .content(
                                StackPanel::new()
                                    .orientation(Orientation::Horizontal)
                                    .spacing(8.0)
                                    .children((
                                        FontIcon::new().glyph("\u{E713}"),
                                        TextBlock::new().text(t(Testo::Impostazioni)),
                                    )),
                            ),
                    ),
            ))
            .into()
    }

    fn quanti_fogli(&self, vista: &mut ViewContext<Self>) -> View {
        let n = self.impostazioni.fogli;
        let libero = !self.occupato;
        StackPanel::new()
            .orientation(Orientation::Horizontal)
            .spacing(8.0)
            .children((
                Button::new()
                    .is_enabled(libero && n > 1)
                    .on_click(vista.message(Messaggio::Meno))
                    .content("−"),
                NumberBox::new()
                    .minimum(1.0)
                    .maximum(MAX_FOGLI as f64)
                    .value(n as f64)
                    .is_enabled(libero)
                    .width(90.0)
                    .on_value_changed(vista.callback(Messaggio::Fogli)),
                Button::new()
                    .is_enabled(libero && n < MAX_FOGLI)
                    .on_click(vista.message(Messaggio::Piu))
                    .content("+"),
            ))
            .into()
    }

    fn scelta(
        &self,
        voci: Vec<String>,
        scelta: Option<usize>,
        cambia: Callback<Option<usize>>,
    ) -> View {
        ComboBox::new()
            .items_source(voci)
            .selected_index(scelta.unwrap_or(0))
            .is_enabled(!self.occupato)
            .min_width(210.0)
            .on_selection_changed(cambia)
            .into()
    }

    /// Che cosa vuol dire la scelta dei numeri con queste cartelle per foglio.
    fn spiega_numeri(&self) -> Testo {
        match (self.impostazioni.numeri, self.impostazioni.per_foglio) {
            (Numeri::Caso, _) => Testo::CasoSpiegazione,
            (Numeri::Serie, 6) => Testo::SerieGiusta,
            (Numeri::Serie, n) if n < 6 => Testo::SeriePoche,
            (Numeri::Serie, _) => Testo::SerieTante,
        }
    }

    fn interruttore(&self, si: bool, cambia: Callback<bool>) -> View {
        // WinUI scrive «On/Off» nella lingua di Windows: come in Plancia lo nascondiamo
        // stringendo l'interruttore e scriviamo «Sì/No» nella lingua di Rustbox.
        StackPanel::new()
            .orientation(Orientation::Horizontal)
            .spacing(12.0)
            .children((
                TextBlock::new()
                    .text(t(if si { Testo::Si } else { Testo::No }))
                    .vertical_alignment(VerticalAlignment::Center),
                ToggleSwitch::new()
                    .is_on(si)
                    .is_enabled(!self.occupato)
                    .min_width(0.0)
                    .width(44.0)
                    .on_toggled(cambia),
            ))
            .into()
    }

    fn avviso(&self, vista: &mut ViewContext<Self>) -> View {
        let barra = |gravita, testo: String| {
            InfoBar::new()
                .severity(gravita)
                .message(testo)
                .is_closable(false)
                .is_open(true)
        };
        match &self.avviso {
            None => View::empty(),
            Some(Avviso::Errore(e)) => barra(InfoBarSeverity::Error, e.clone()).into(),
            Some(Avviso::Creato(p)) => StackPanel::new()
                .spacing(8.0)
                .children((
                    barra(
                        InfoBarSeverity::Success,
                        format!("{}\n{}", con(Testo::Creato, p.display()), t(Testo::Consiglio)),
                    ),
                    Button::new()
                        .on_click(vista.message(Messaggio::Apri))
                        .content(t(Testo::Apri)),
                ))
                .into(),
        }
    }
}

impl Component for Ambordo {
    type Input = ();
    type Message = Messaggio;

    fn create(_: &(), contesto: &ComponentContext<Self>) -> Self {
        // L'icona si mette quando la finestra esiste già.
        contesto.spawn_background(|_| {
            std::thread::sleep(Duration::from_millis(250));
            Messaggio::Pronta
        });
        Ambordo {
            impostazioni: Impostazioni::leggi(),
            occupato: false,
            avviso: None,
        }
    }

    fn update(&mut self, messaggio: Messaggio, contesto: &ComponentContext<Self>) {
        match messaggio {
            Messaggio::Fogli(Some(n)) => self.fogli(n as usize),
            // Casella svuotata: resta il numero di prima.
            Messaggio::Fogli(None) => {}
            Messaggio::Piu => self.fogli(self.impostazioni.fogli + 1),
            Messaggio::Meno => self.fogli(self.impostazioni.fogli - 1),
            Messaggio::PerFoglio(Some(i)) => self.impostazioni.per_foglio = PER_FOGLIO[i],
            Messaggio::Numeri(Some(i)) => self.impostazioni.numeri = NUMERI[i].0,
            Messaggio::PerFoglio(None) | Messaggio::Numeri(None) => {}
            Messaggio::Spunte(si) => self.impostazioni.spunte = si,
            Messaggio::ApriDopo(si) => self.impostazioni.apri = si,
            Messaggio::Crea if !self.occupato => {
                self.occupato = true;
                self.avviso = None;
                let impostazioni = self.impostazioni.clone();
                contesto.spawn_background(move |_| Messaggio::Creato(crea(impostazioni)));
            }
            Messaggio::Crea => {}
            Messaggio::Creato(esito) => {
                self.occupato = false;
                self.avviso = match esito {
                    Ok(None) => None,
                    Ok(Some(p)) => {
                        self.impostazioni.cartella = p.parent().map(PathBuf::from);
                        match if self.impostazioni.apri { apri(&p) } else { Ok(()) } {
                            Ok(()) => Some(Avviso::Creato(p)),
                            Err(e) => Some(Avviso::Errore(e)),
                        }
                    }
                    Err(e) => Some(Avviso::Errore(e)),
                };
            }
            Messaggio::Apri => {
                if let Some(Avviso::Creato(p)) = &self.avviso
                    && let Err(e) = apri(p)
                {
                    self.avviso = Some(Avviso::Errore(e));
                }
            }
            Messaggio::Plancia => {
                if !rustbox::plancia::apri("ambordo") {
                    self.avviso = Some(Avviso::Errore(t(Testo::SenzaPlancia).into()));
                }
            }
            Messaggio::Pronta => rustbox::finestra::icona(),
        }
    }

    fn view(&self, _: &(), vista: &mut ViewContext<Self>) -> View {
        vista.window_title("Ambordo");
        vista.window_visuals(
            WindowVisuals::new()
                .client_size(680.0, 680.0)
                .backdrop(WindowBackdrop::Mica),
        );
        let totale = self.impostazioni.fogli * self.impostazioni.per_foglio;
        let fogli = self.quanti_fogli(vista);
        let spunte = self.interruttore(
            self.impostazioni.spunte,
            vista.callback(Messaggio::Spunte),
        );
        let apri_dopo = self.interruttore(
            self.impostazioni.apri,
            vista.callback(Messaggio::ApriDopo),
        );
        let per_foglio = self.scelta(
            PER_FOGLIO.iter().map(usize::to_string).collect(),
            PER_FOGLIO
                .iter()
                .position(|n| *n == self.impostazioni.per_foglio),
            vista.callback(Messaggio::PerFoglio),
        );
        let numeri = self.scelta(
            NUMERI.iter().map(|(_, nome)| t(*nome).to_string()).collect(),
            NUMERI
                .iter()
                .position(|(n, _)| *n == self.impostazioni.numeri),
            vista.callback(Messaggio::Numeri),
        );
        ScrollViewer::new()
            .content(
                StackPanel::new()
                    .margin(Thickness::new(32.0, 24.0, 32.0, 24.0))
                    .children((
                        Self::intestazione(vista),
                        Self::riga(
                            t(Testo::QuantiFogli),
                            con(Testo::TotaleCartelle, totale),
                            fogli,
                        ),
                        Self::riga(
                            t(Testo::PerFoglio),
                            t(Testo::PerFoglioSpiegazione).into(),
                            per_foglio,
                        ),
                        Self::riga(t(Testo::Numeri), t(self.spiega_numeri()).into(), numeri),
                        Self::riga(
                            t(Testo::Spunte),
                            t(Testo::SpunteSpiegazione).into(),
                            spunte,
                        ),
                        Self::riga(t(Testo::ApriDopo), String::new(), apri_dopo),
                        Button::new()
                            .style(ButtonStyle::Accent)
                            .is_enabled(!self.occupato)
                            .margin(Thickness::new(0.0, 12.0, 0.0, 16.0))
                            .on_click(vista.message(Messaggio::Crea))
                            .content(t(Testo::CreaPdf)),
                        self.avviso(vista),
                    )),
            )
            .into()
    }
}

pub fn avvia() {
    if let Err(e) = App::run_component::<Ambordo>(()) {
        eprintln!("Impossibile aprire la finestra: {e}");
    }
}
