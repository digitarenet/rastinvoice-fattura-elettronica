// Copyright (c) 2026 Andrea Re - info@digitare.net
// Autore: Andrea Re @ 2026 - info@digitare.net
//
// PDF della fattura con il foglio di stile AssoSoftware. La vista Moderna ha
// un generatore PDF proprio (rustinvoice-render), mentre la pagina prodotta
// dal foglio di stile è HTML libero: per impaginarla serve un motore web.
// Si usa quello del sistema, in una finestra nascosta che carica solo la
// pagina (senza script e senza accesso ai comandi dell'applicazione), e lo si
// fa stampare direttamente su file:
// - Linux: WebKitGTK, stampa su file PDF senza finestra di dialogo;
// - Windows: WebView2, PrintToPdf;
// - macOS: WKWebView, operazione di stampa salvata su file (macOS 11 e
//   successivi; sulle versioni precedenti l'interfaccia apre la finestra di
//   stampa del sistema, che ha già il pulsante PDF).

use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;
use std::sync::{LazyLock, Mutex};
use std::time::Duration;
use tauri::Manager;

/// Errore restituito quando la piattaforma non sa creare il PDF da sola.
pub const NON_SUPPORTATO: &str = "pdf-foglio-non-supportato";

/// Tempo massimo per caricare e stampare la pagina.
const ATTESA: Duration = Duration::from_secs(60);

/// Tempo massimo per la finestra di stampa del sistema (macOS).
const ATTESA_DIALOGO: Duration = Duration::from_secs(3600);

/// Ultimo PDF creato, per file e documento del lotto: il visualizzatore lo
/// legge più volte (anteprima, byte, salvataggio, apertura esterna).
static ULTIMO: Mutex<Option<(String, usize, Vec<u8>)>> = Mutex::new(None);

static CONTATORE: AtomicU64 = AtomicU64::new(0);

/// Pagine in attesa di stampa, servite dal protocollo interno.
static PAGINE: LazyLock<Mutex<HashMap<u64, String>>> = LazyLock::new(Default::default);

/// Nome del protocollo interno che serve le pagine da stampare.
pub const PROTOCOLLO: &str = "rastpdf";

/// Indirizzo del protocollo interno: su Windows WebView2 lo espone come
/// sottodominio http di localhost.
fn indirizzo_base() -> String {
    if cfg!(windows) {
        format!("http://{PROTOCOLLO}.localhost")
    } else {
        format!("{PROTOCOLLO}://localhost")
    }
}

/// Vero per gli indirizzi del protocollo interno.
pub fn indirizzo_interno(url: &tauri::Url) -> bool {
    url.scheme() == PROTOCOLLO
        || (url.scheme() == "http" && url.host_str() == Some(&format!("{PROTOCOLLO}.localhost")))
}

/// Risponde al protocollo interno con la pagina richiesta.
pub fn protocollo(richiesta: tauri::http::Request<Vec<u8>>) -> tauri::http::Response<Vec<u8>> {
    let pagina = richiesta
        .uri()
        .path()
        .trim_start_matches('/')
        .parse::<u64>()
        .ok()
        .and_then(|n| PAGINE.lock().ok()?.get(&n).cloned());
    match pagina {
        Some(html) => tauri::http::Response::builder()
            .header("Content-Type", "text/html; charset=utf-8")
            .body(html.into_bytes()),
        None => tauri::http::Response::builder()
            .status(404)
            .body(Vec::new()),
    }
    .unwrap_or_default()
}

/// PDF già creato per il documento indicato.
pub fn ultimo(file: &str, corpo: usize) -> Option<Vec<u8>> {
    let g = ULTIMO.lock().ok()?;
    match g.as_ref() {
        Some((f, c, dati)) if f == file && *c == corpo => Some(dati.clone()),
        _ => None,
    }
}

/// Crea il PDF della pagina e lo conserva per il documento indicato.
pub async fn prepara(
    app: tauri::AppHandle,
    file: String,
    corpo: usize,
    html: String,
) -> Result<(), String> {
    if !cfg!(any(target_os = "linux", windows, target_os = "macos")) {
        return Err(NON_SUPPORTATO.into());
    }
    let dati = tauri::async_runtime::spawn_blocking(move || genera(&app, &html, true))
        .await
        .map_err(|e| e.to_string())??;
    if let Ok(mut g) = ULTIMO.lock() {
        *g = Some((file, corpo, dati));
    }
    Ok(())
}

/// Stampa la pagina con la finestra di stampa del sistema. Serve su macOS,
/// dove `print()` dentro un iframe della vista web non fa nulla.
pub async fn stampa(app: tauri::AppHandle, html: String) -> Result<(), String> {
    if !cfg!(target_os = "macos") {
        return Err(NON_SUPPORTATO.into());
    }
    tauri::async_runtime::spawn_blocking(move || genera(&app, &html, false))
        .await
        .map_err(|e| e.to_string())?
        .map(|_| ())
}

/// Pagina da stampare: niente script, qualunque cosa contenga il foglio.
fn pagina_sicura(html: &str) -> String {
    let meta = r#"<meta http-equiv="Content-Security-Policy" content="default-src 'none'; img-src data:; style-src 'unsafe-inline'; font-src data:"><meta charset="utf-8">"#;
    // Il meta va all'inizio dell'intestazione, prima di qualsiasi contenuto.
    let minuscolo = html.to_ascii_lowercase();
    if let Some(i) = minuscolo.find("<head") {
        if let Some(fine) = minuscolo[i..].find('>') {
            let p = i + fine + 1;
            return format!("{}{meta}{}", &html[..p], &html[p..]);
        }
    }
    format!("<!DOCTYPE html><html><head>{meta}</head><body>{html}</body></html>")
}

/// Carica la pagina in una finestra nascosta, la stampa su file e ne legge i
/// byte; con `su_file` falso la manda invece alla finestra di stampa.
fn genera(app: &tauri::AppHandle, html: &str, su_file: bool) -> Result<Vec<u8>, String> {
    let cartella = app
        .path()
        .app_cache_dir()
        .map_err(|e| e.to_string())?
        .join("pdf");
    std::fs::create_dir_all(&cartella).map_err(|e| e.to_string())?;
    let n = CONTATORE.fetch_add(1, Ordering::Relaxed);
    let destinazione = cartella.join(format!("fattura-{}-{n}.pdf", std::process::id()));
    let _ = std::fs::remove_file(&destinazione);

    // La pagina si serve con un protocollo interno (vedi `protocollo`): gli
    // indirizzi data: non vanno bene, perché Tauri li ricompone senza
    // codifica e il primo `#` del foglio di stile tronca la pagina.
    if let Ok(mut p) = PAGINE.lock() {
        p.insert(n, pagina_sicura(html));
    }
    let url = tauri::Url::parse(&format!("{}/{n}", indirizzo_base())).map_err(|e| e.to_string())?;

    let (invia, ricevi) = mpsc::channel::<Result<(), String>>();
    let etichetta = format!("pdf-{n}");
    let percorso = destinazione.clone();
    let invia_carica = invia.clone();
    let finestra =
        tauri::WebviewWindowBuilder::new(app, &etichetta, tauri::WebviewUrl::External(url))
            .title("PDF")
            .visible(false)
            .focused(false)
            .skip_taskbar(true)
            .inner_size(900.0, 1200.0)
            .on_page_load(move |webview, payload| {
                if payload.event() != tauri::webview::PageLoadEvent::Finished {
                    return;
                }
                let invia = invia_carica.clone();
                let percorso = percorso.clone();
                let app = webview.app_handle().clone();
                let esito = webview.with_webview(move |p| {
                    if su_file {
                        stampa_su_file(p, &percorso, invia.clone())
                    } else {
                        stampa_con_dialogo(p, &app, invia.clone())
                    }
                });
                if let Err(e) = esito {
                    let _ = invia_carica.send(Err(e.to_string()));
                }
            })
            .build()
            .map_err(|e| e.to_string())?;

    // Con la finestra di stampa si attende la scelta dell'utente.
    let attesa = if su_file { ATTESA } else { ATTESA_DIALOGO };
    let esito = ricevi
        .recv_timeout(attesa)
        .map_err(|_| "tempo scaduto nella creazione del PDF".to_string())
        .and_then(|r| r);
    let _ = finestra.destroy();
    if let Ok(mut p) = PAGINE.lock() {
        p.remove(&n);
    }
    drop(invia);
    esito?;
    if !su_file {
        return Ok(Vec::new());
    }
    let dati = std::fs::read(&destinazione).map_err(|e| e.to_string());
    let _ = std::fs::remove_file(&destinazione);
    let dati = dati?;
    if !dati.starts_with(b"%PDF") {
        return Err("il PDF creato non è valido".into());
    }
    Ok(dati)
}

// ---------------------------------------------------------------- Linux

#[cfg(target_os = "linux")]
fn stampa_su_file(
    p: tauri::webview::PlatformWebview,
    destinazione: &Path,
    invia: mpsc::Sender<Result<(), String>>,
) {
    use std::cell::RefCell;
    use webkit2gtk::PrintOperationExt;

    thread_local! {
        // Operazioni in corso: restano vive fino alla fine della stampa.
        static IN_CORSO: RefCell<Vec<webkit2gtk::PrintOperation>> = const { RefCell::new(Vec::new()) };
    }

    let webview = p.inner();
    let op = webkit2gtk::PrintOperation::new(&webview);

    let impostazioni = gtk::PrintSettings::new();
    impostazioni.set_printer("Print to File");
    impostazioni.set(gtk::PRINT_SETTINGS_OUTPUT_FILE_FORMAT, Some("pdf"));
    impostazioni.set(
        gtk::PRINT_SETTINGS_OUTPUT_URI,
        Some(&uri_file(destinazione)),
    );
    let a4 = gtk::PaperSize::new(Some(gtk::PAPER_NAME_A4));
    impostazioni.set_paper_size(&a4);
    let pagina = gtk::PageSetup::new();
    pagina.set_paper_size(&a4);
    // Margini di 1 cm.
    pagina.set_top_margin(10.0, gtk::Unit::Mm);
    pagina.set_bottom_margin(10.0, gtk::Unit::Mm);
    pagina.set_left_margin(10.0, gtk::Unit::Mm);
    pagina.set_right_margin(10.0, gtk::Unit::Mm);
    op.set_print_settings(&impostazioni);
    op.set_page_setup(&pagina);

    fn rilascia(op: &webkit2gtk::PrintOperation) {
        let op = op.clone();
        gtk::glib::idle_add_local_once(move || {
            IN_CORSO.with(|v| v.borrow_mut().retain(|o| o != &op));
        });
    }
    let invia_errore = invia.clone();
    op.connect_failed(move |op, e| {
        let _ = invia_errore.send(Err(e.to_string()));
        rilascia(op);
    });
    op.connect_finished(move |op| {
        let _ = invia.send(Ok(()));
        rilascia(op);
    });
    IN_CORSO.with(|v| v.borrow_mut().push(op.clone()));
    op.print();
}

#[cfg(target_os = "linux")]
fn uri_file(p: &Path) -> String {
    tauri::Url::from_file_path(p)
        .map(|u| u.to_string())
        .unwrap_or_else(|_| format!("file://{}", p.display()))
}

// -------------------------------------------------------------- Windows

#[cfg(windows)]
fn stampa_su_file(
    p: tauri::webview::PlatformWebview,
    destinazione: &Path,
    invia: mpsc::Sender<Result<(), String>>,
) {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2Environment6, ICoreWebView2_7, COREWEBVIEW2_PRINT_ORIENTATION_PORTRAIT,
    };
    use webview2_com::PrintToPdfCompletedHandler;
    use windows::core::{Interface, HSTRING};

    let esito = (|| -> windows::core::Result<()> {
        unsafe {
            let webview = p.controller().CoreWebView2()?.cast::<ICoreWebView2_7>()?;
            let ambiente = p.environment().cast::<ICoreWebView2Environment6>()?;
            let imp = ambiente.CreatePrintSettings()?;
            // A4 in pollici, margini di 1 cm.
            imp.SetOrientation(COREWEBVIEW2_PRINT_ORIENTATION_PORTRAIT)?;
            imp.SetPageWidth(8.27)?;
            imp.SetPageHeight(11.69)?;
            imp.SetMarginTop(0.39)?;
            imp.SetMarginBottom(0.39)?;
            imp.SetMarginLeft(0.39)?;
            imp.SetMarginRight(0.39)?;
            imp.SetShouldPrintBackgrounds(true)?;
            imp.SetShouldPrintHeaderAndFooter(false)?;
            let percorso = HSTRING::from(destinazione.as_os_str());
            let invia_fine = invia.clone();
            let gestore = PrintToPdfCompletedHandler::create(Box::new(move |errore, riuscito| {
                let r = if errore.is_ok() && riuscito {
                    Ok(())
                } else {
                    Err("la creazione del PDF non è riuscita".to_string())
                };
                let _ = invia_fine.send(r);
                Ok(())
            }));
            webview.PrintToPdf(&percorso, &imp, &gestore)
        }
    })();
    if let Err(e) = esito {
        let _ = invia.send(Err(e.to_string()));
    }
}

// ---------------------------------------------------------------- macOS

#[cfg(target_os = "macos")]
fn stampa_su_file(
    p: tauri::webview::PlatformWebview,
    destinazione: &Path,
    invia: mpsc::Sender<Result<(), String>>,
) {
    if let Err(e) = macos::stampa(&p, Some(destinazione), p.ns_window(), invia.clone()) {
        let _ = invia.send(Err(e));
    }
}

#[cfg(target_os = "macos")]
fn stampa_con_dialogo(
    p: tauri::webview::PlatformWebview,
    app: &tauri::AppHandle,
    invia: mpsc::Sender<Result<(), String>>,
) {
    // La finestra di stampa si apre sopra la finestra del programma, non sopra
    // quella nascosta che contiene la pagina.
    let finestra = app
        .get_webview_window("main")
        .and_then(|f| f.ns_window().ok())
        .unwrap_or_else(|| p.ns_window());
    if let Err(e) = macos::stampa(&p, None, finestra, invia.clone()) {
        let _ = invia.send(Err(e));
    }
}

#[cfg(target_os = "macos")]
mod macos {
    use super::NON_SUPPORTATO;
    use objc2::rc::Retained;
    use objc2::runtime::{AnyClass, AnyObject, Bool, NSObject};
    use objc2::{define_class, msg_send, sel, AllocAnyThread, DefinedClass};
    use objc2_foundation::{NSPoint, NSRect, NSSize, NSString, NSURL};
    use std::cell::RefCell;
    use std::ffi::c_void;
    use std::path::Path;
    use std::sync::mpsc::Sender;
    use std::sync::Mutex;

    #[link(name = "AppKit", kind = "framework")]
    unsafe extern "C" {
        static NSPrintSaveJob: &'static NSString;
        static NSPrintJobSavingURL: &'static NSString;
    }

    // A4 in punti tipografici, con margini di 1 cm come su Linux e Windows.
    const LARGHEZZA: f64 = 595.28;
    const ALTEZZA: f64 = 841.89;
    const MARGINE: f64 = 28.35;

    type Esito = Sender<Result<(), String>>;

    define_class!(
        // Riceve la fine dell'operazione di stampa, che su WKWebView è
        // asincrona: `runOperation` resterebbe bloccato.
        #[unsafe(super(NSObject))]
        #[name = "RastInvoiceFineStampa"]
        #[ivars = Mutex<Option<(Esito, bool)>>]
        struct FineStampa;

        impl FineStampa {
            #[unsafe(method(stampaFinita:riuscita:contesto:))]
            fn finita(&self, _op: *mut AnyObject, riuscita: Bool, _contesto: *mut c_void) {
                if let Some((invia, su_file)) = self.ivars().lock().ok().and_then(|mut g| g.take()) {
                    // Con la finestra di stampa, Annulla non è un errore.
                    let _ = invia.send(if riuscita.as_bool() || !su_file {
                        Ok(())
                    } else {
                        Err("stampa su file non riuscita".into())
                    });
                }
            }
        }
    );

    thread_local! {
        // Delegati delle stampe in corso: AppKit non li trattiene.
        static IN_CORSO: RefCell<Vec<Retained<FineStampa>>> = const { RefCell::new(Vec::new()) };
    }

    /// Stampa con WKWebView: su file senza finestre se c'è la destinazione,
    /// altrimenti con la finestra di stampa del sistema sopra `finestra`.
    pub fn stampa(
        p: &tauri::webview::PlatformWebview,
        destinazione: Option<&Path>,
        finestra: *mut c_void,
        invia: Esito,
    ) -> Result<(), String> {
        let webview = p.inner() as *mut AnyObject;
        let webview = unsafe { webview.as_ref() }.ok_or("vista web non disponibile")?;
        let finestra = unsafe { (finestra as *mut AnyObject).as_ref() }.ok_or("finestra non disponibile")?;
        // printOperationWithPrintInfo: esiste da macOS 11.
        let supportato: bool =
            unsafe { msg_send![webview, respondsToSelector: sel!(printOperationWithPrintInfo:)] };
        if !supportato {
            return Err(NON_SUPPORTATO.into());
        }
        let classe = AnyClass::get(c"NSPrintInfo").ok_or("NSPrintInfo non disponibile")?;
        unsafe {
            // Sfondi e colori come a video (macOS 13.3 e successivi).
            let configurazione: *mut AnyObject = msg_send![webview, configuration];
            if let Some(configurazione) = configurazione.as_ref() {
                let preferenze: *mut AnyObject = msg_send![configurazione, preferences];
                if let Some(preferenze) = preferenze.as_ref() {
                    let ok: bool =
                        msg_send![preferenze, respondsToSelector: sel!(setShouldPrintBackgrounds:)];
                    if ok {
                        let _: () = msg_send![preferenze, setShouldPrintBackgrounds: Bool::YES];
                    }
                }
            }
            let condivisa: *mut AnyObject = msg_send![classe, sharedPrintInfo];
            let info: Retained<AnyObject> = Retained::from_raw(msg_send![condivisa, copy])
                .ok_or("NSPrintInfo non disponibile")?;
            let _: () = msg_send![&*info, setPaperSize: NSSize::new(LARGHEZZA, ALTEZZA)];
            let _: () = msg_send![&*info, setOrientation: 0isize]; // verticale
            let _: () = msg_send![&*info, setTopMargin: MARGINE];
            let _: () = msg_send![&*info, setBottomMargin: MARGINE];
            let _: () = msg_send![&*info, setLeftMargin: MARGINE];
            let _: () = msg_send![&*info, setRightMargin: MARGINE];
            // Larghezza adattata alla pagina, altezza divisa in più pagine.
            let _: () = msg_send![&*info, setHorizontalPagination: 1isize];
            let _: () = msg_send![&*info, setVerticalPagination: 0isize];
            let _: () = msg_send![&*info, setHorizontallyCentered: Bool::NO];
            let _: () = msg_send![&*info, setVerticallyCentered: Bool::NO];
            if let Some(destinazione) = destinazione {
                let _: () = msg_send![&*info, setJobDisposition: NSPrintSaveJob];
                let url =
                    NSURL::from_file_path(destinazione).ok_or("percorso del PDF non valido")?;
                let dizionario: *mut AnyObject = msg_send![&*info, dictionary];
                let dizionario = dizionario.as_ref().ok_or("NSPrintInfo non disponibile")?;
                let _: () = msg_send![dizionario, setObject: &*url, forKey: NSPrintJobSavingURL];
            }

            let op: *mut AnyObject = msg_send![webview, printOperationWithPrintInfo: &*info];
            let op = op.as_ref().ok_or("stampa non disponibile")?;
            let dialogo = Bool::new(destinazione.is_none());
            let _: () = msg_send![op, setShowsPrintPanel: dialogo];
            let _: () = msg_send![op, setShowsProgressPanel: dialogo];
            // Senza una cornice la vista di stampa di WKWebView produce pagine bianche.
            let vista: *mut AnyObject = msg_send![op, view];
            if let Some(vista) = vista.as_ref() {
                let cornice = NSRect::new(
                    NSPoint::new(0.0, 0.0),
                    NSSize::new(LARGHEZZA - 2.0 * MARGINE, ALTEZZA - 2.0 * MARGINE),
                );
                let _: () = msg_send![vista, setFrame: cornice];
            }

            let delegato = FineStampa::alloc()
                .set_ivars(Mutex::new(Some((invia, destinazione.is_some()))));
            let delegato: Retained<FineStampa> = msg_send![super(delegato), init];
            IN_CORSO.with(|v| {
                let mut v = v.borrow_mut();
                v.retain(|d| d.ivars().lock().is_ok_and(|g| g.is_some()));
                v.push(delegato.clone());
            });
            let _: () = msg_send![
                op,
                runOperationModalForWindow: finestra,
                delegate: &*delegato,
                didRunSelector: sel!(stampaFinita:riuscita:contesto:),
                contextInfo: std::ptr::null_mut::<c_void>()
            ];
        }
        Ok(())
    }
}

#[cfg(not(target_os = "macos"))]
fn stampa_con_dialogo(
    _: tauri::webview::PlatformWebview,
    _: &tauri::AppHandle,
    invia: mpsc::Sender<Result<(), String>>,
) {
    let _ = invia.send(Err(NON_SUPPORTATO.into()));
}

#[cfg(not(any(target_os = "linux", windows, target_os = "macos")))]
fn stampa_su_file(
    _: tauri::webview::PlatformWebview,
    _: &Path,
    invia: mpsc::Sender<Result<(), String>>,
) {
    let _ = invia.send(Err(NON_SUPPORTATO.into()));
}

#[cfg(test)]
mod test {
    use super::pagina_sicura;

    #[test]
    fn script_bloccati() {
        let p = pagina_sicura("<html><HEAD><title>x</title></head><body></body></html>");
        assert!(p.starts_with("<html><HEAD><meta http-equiv=\"Content-Security-Policy\""));
        let p = pagina_sicura("<p>solo corpo</p>");
        assert!(p.contains("default-src 'none'"));
    }
}
