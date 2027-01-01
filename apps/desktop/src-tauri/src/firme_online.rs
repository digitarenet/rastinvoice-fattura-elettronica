// Copyright (c) 2026 Andrea Re - info@digitare.net
// Autore: Andrea Re @ 2026 - info@digitare.net
//
// Dati in rete per la verifica delle firme: elenco dei certificatori
// accreditati AgID e liste dei certificati revocati (CRL).
//
// Tutto viene salvato nella cartella dati (sottocartella `fiducia`) e
// riusato finché è aggiornato; senza connessione si usa la copia salvata,
// se c'è, altrimenti il nucleo segnala "non verificabile". Si scarica solo
// con il consenso dell'utente (`in_rete`), altrimenti si usano le copie salvate.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

use rustinvoice_core::fiducia::{ElencoCertificatori, URL_ELENCO_AGID};

/// Dimensione massima accettata per elenco e CRL.
const MAX_BYTE: u64 = 64 * 1024 * 1024;
/// Dopo quanto tempo si riscarica l'elenco dei certificatori.
const VALIDITA_ELENCO: Duration = Duration::from_secs(7 * 24 * 3600);
/// Tempo massimo per ogni scaricamento.
const ATTESA: Duration = Duration::from_secs(15);

/// Elenco già letto, condiviso tra le verifiche.
static ELENCO: Mutex<Option<(SystemTime, Arc<ElencoCertificatori>)>> = Mutex::new(None);

fn cartella(dir_dati: &Path) -> PathBuf {
    dir_dati.join("fiducia")
}

fn scarica(url: &str) -> Option<Vec<u8>> {
    let agente: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(ATTESA))
        .build()
        .into();
    let risposta = agente
        .get(url)
        .header("User-Agent", "RastInvoice")
        .call()
        .ok()?;
    let mut byte = Vec::new();
    risposta
        .into_body()
        .into_reader()
        .take(MAX_BYTE)
        .read_to_end(&mut byte)
        .ok()?;
    (!byte.is_empty()).then_some(byte)
}

fn eta(p: &Path) -> Option<Duration> {
    let m = std::fs::metadata(p).ok()?.modified().ok()?;
    SystemTime::now().duration_since(m).ok()
}

/// Elenco dei certificatori accreditati: dalla memoria, dal disco o dalla rete.
pub fn elenco(dir_dati: &Path, in_rete: bool) -> Option<Arc<ElencoCertificatori>> {
    if let Ok(g) = ELENCO.lock() {
        if let Some((quando, e)) = g.as_ref() {
            if quando.elapsed().is_ok_and(|d| d < VALIDITA_ELENCO) {
                return Some(e.clone());
            }
        }
    }
    let dir = cartella(dir_dati);
    let file = dir.join("TSL-IT.xml");
    let recente = eta(&file).is_some_and(|d| d < VALIDITA_ELENCO);
    let mut xml = if recente { std::fs::read(&file).ok() } else { None };
    if xml.is_none() && in_rete {
        if let Some(nuovo) = scarica(URL_ELENCO_AGID) {
            if ElencoCertificatori::da_xml(&nuovo).is_ok() {
                let _ = std::fs::create_dir_all(&dir);
                let _ = std::fs::write(&file, &nuovo);
                xml = Some(nuovo);
            }
        }
    }
    // Senza rete va bene anche una copia meno recente.
    let xml = xml.or_else(|| std::fs::read(&file).ok())?;
    let e = Arc::new(ElencoCertificatori::da_xml(&xml).ok()?);
    if let Ok(mut g) = ELENCO.lock() {
        *g = Some((SystemTime::now(), e.clone()));
    }
    Some(e)
}

/// Nome del file di cache per l'indirizzo di una CRL.
fn nome_crl(url: &str) -> String {
    let mut n: String = url
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    n.truncate(150);
    format!("{n}.crl")
}

/// CRL pubblicata a `url`: dalla cache finché è valida, altrimenti dalla rete.
pub fn crl(dir_dati: &Path, url: &str, in_rete: bool) -> Option<Vec<u8>> {
    let dir = cartella(dir_dati).join("crl");
    let file = dir.join(nome_crl(url));
    let salvata = std::fs::read(&file).ok();
    let valida = salvata
        .as_deref()
        .and_then(rustinvoice_core::revoca::crl_valida_fino)
        .is_some_and(|fino| fino > chrono::Utc::now());
    if valida || !in_rete {
        return salvata;
    }
    match scarica(url) {
        Some(nuova) => {
            let _ = std::fs::create_dir_all(&dir);
            let _ = std::fs::write(&file, &nuova);
            Some(nuova)
        }
        // Senza rete si passa la copia salvata: il nucleo la segnala come non aggiornata.
        None => salvata,
    }
}

/// Testo per i controlli non eseguiti perché la verifica in rete è disattivata.
pub const SENZA_CONSENSO: &str =
    "verifica in rete non autorizzata: si può attivare nelle Impostazioni";

/// Sostituisce i messaggi di "nessuna connessione" quando manca il consenso.
pub fn spiega_senza_consenso(dettaglio: &mut String) {
    if dettaglio.contains("nessuna connessione") {
        *dettaglio = SENZA_CONSENSO.to_owned();
    }
}
