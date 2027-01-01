// Copyright (c) 2026 Andrea Re - info@digitare.net
// Autore: Andrea Re @ 2026 - info@digitare.net
//
// Controllo delle nuove versioni pubblicate su GitHub. È facoltativo e
// disattivato in modo predefinito: l'applicazione non si collega a Internet
// se l'utente non acconsente (finestra al secondo avvio o impostazioni). Non
// viene inviato alcun dato oltre alla normale richiesta HTTP. Con la nuova
// versione si legge anche il registro delle modifiche, per mostrare le novità
// rispetto alla versione in uso.
//
// Su Linux, per i pacchetti scaricati da GitHub (AppImage, .deb, .rpm), la
// nuova versione può essere anche scaricata e installata dall'applicazione.
// Il file scaricato viene installato solo se la sua firma corrisponde alla
// chiave pubblica inclusa nel programma in fase di compilazione. Le versioni
// degli store (Microsoft Store, Mac App Store, Flathub, Snap) si aggiornano
// tramite lo store e non usano questo meccanismo.

use serde::Serialize;
use std::io::Read;
use std::time::Duration;

/// Indirizzo dell'ultima release pubblicata (le bozze non compaiono).
const URL_ULTIMA: &str = "https://api.github.com/repos/digitarenet/rastinvoice-fattura-elettronica/releases/latest";
/// Pagina del sito da aprire per scaricare la nuova versione: ha i link
/// diretti ai file e agli store, più semplice della pagina di GitHub.
pub const URL_DOWNLOAD: &str = "https://www.rastinvoice.it/#scarica";
/// Descrizione delle versioni pubblicate per l'aggiornamento integrato, con
/// indirizzo e firma di ogni pacchetto.
#[cfg(target_os = "linux")]
const URL_MANIFESTO: &str = "https://github.com/digitarenet/rastinvoice-fattura-elettronica/releases/latest/download/latest.json";
/// Chiave pubblica con cui verificare la firma dei pacchetti. La imposta il
/// workflow di rilascio; senza chiave l'aggiornamento integrato è disattivato
/// e resta solo il collegamento alla pagina di download.
const CHIAVE_PUBBLICA: Option<&str> = option_env!("RASTINVOICE_CHIAVE_AGGIORNAMENTI");
/// Registro delle modifiche della versione indicata (`{}` = etichetta).
const URL_REGISTRO: &str = "https://raw.githubusercontent.com/digitarenet/rastinvoice-fattura-elettronica/{}/docs/CHANGELOG.md";
/// Dimensione massima della risposta letta.
const MAX_BYTE: u64 = 1024 * 1024;
/// Tempo massimo per ogni richiesta.
const ATTESA: Duration = Duration::from_secs(15);
/// Numero massimo di versioni e di voci per versione mostrate tra le novità.
const MAX_VERSIONI: usize = 30;
const MAX_VOCI: usize = 40;

/// Esito del controllo.
#[derive(Debug, Clone, Serialize)]
pub struct Esito {
    /// Versione in uso.
    pub attuale: String,
    /// Ultima versione pubblicata.
    pub ultima: String,
    /// `true` se l'ultima versione è più recente di quella in uso.
    pub disponibile: bool,
    /// Novità delle versioni successive a quella in uso, dalla più recente
    /// (vuoto se il registro delle modifiche non è leggibile).
    pub novita: Vec<Novita>,
}

/// Novità di una versione, come nel registro delle modifiche.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Novita {
    pub versione: String,
    pub gruppi: Vec<Gruppo>,
}

/// Gruppo di voci del registro ("Aggiunto", "Modificato", "Corretto").
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Gruppo {
    pub titolo: String,
    pub voci: Vec<String>,
}

/// Legge il testo all'indirizzo indicato.
fn leggi(url: &str, accetta: &str) -> Result<String, String> {
    let agente: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(ATTESA))
        .build()
        .into();
    let risposta = agente
        .get(url)
        .header("User-Agent", "RastInvoice")
        .header("Accept", accetta)
        .call()
        .map_err(|e| format!("controllo non riuscito: {e}"))?;
    let mut testo = String::new();
    risposta
        .into_body()
        .into_reader()
        .take(MAX_BYTE)
        .read_to_string(&mut testo)
        .map_err(|e| format!("risposta non leggibile: {e}"))?;
    Ok(testo)
}

/// Legge l'ultima versione pubblicata e la confronta con quella in uso.
pub fn controlla() -> Result<Esito, String> {
    let testo = leggi(URL_ULTIMA, "application/vnd.github+json")?;
    let json: serde_json::Value =
        serde_json::from_str(&testo).map_err(|e| format!("risposta non valida: {e}"))?;
    let etichetta = json
        .get("tag_name")
        .and_then(|v| v.as_str())
        .ok_or("nessuna versione pubblicata")?;
    let attuale = env!("CARGO_PKG_VERSION").to_string();
    let ultima = etichetta.trim_start_matches(['v', 'V']).to_string();
    let disponibile = piu_recente(&ultima, &attuale);
    // Le novità sono un di più: se il registro non si legge si mostra solo la versione.
    let etichetta_valida = !etichetta.is_empty()
        && etichetta.len() < 40
        && etichetta
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '+'));
    let novita = if disponibile && etichetta_valida {
        leggi(&URL_REGISTRO.replace("{}", etichetta), "text/plain")
            .map(|r| novita(&r, &attuale, &ultima))
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    Ok(Esito {
        attuale,
        ultima,
        disponibile,
        novita,
    })
}

/// Estrae dal registro delle modifiche le versioni più recenti di `attuale`
/// fino a `ultima` compresa. Il registro ha una sezione `## x.y.z` per ogni
/// versione, con gruppi `### Titolo` ed elenchi puntati.
fn novita(registro: &str, attuale: &str, ultima: &str) -> Vec<Novita> {
    let mut elenco: Vec<Novita> = Vec::new();
    let mut dentro = false;
    for riga in registro.lines() {
        let riga = riga.trim_end();
        if let Some(titolo) = riga.strip_prefix("## ") {
            let versione = titolo.split_whitespace().next().unwrap_or("").to_string();
            dentro = !versione.is_empty()
                && piu_recente(&versione, attuale)
                && !piu_recente(&versione, ultima)
                && elenco.len() < MAX_VERSIONI;
            if dentro {
                elenco.push(Novita {
                    versione,
                    gruppi: Vec::new(),
                });
            }
        } else if !dentro {
            continue;
        } else if let Some(titolo) = riga.strip_prefix("### ") {
            if let Some(v) = elenco.last_mut() {
                v.gruppi.push(Gruppo {
                    titolo: titolo.trim().to_string(),
                    voci: Vec::new(),
                });
            }
        } else if let Some(voce) = riga.trim_start().strip_prefix("- ") {
            let Some(v) = elenco.last_mut() else { continue };
            if v.gruppi.is_empty() {
                v.gruppi.push(Gruppo {
                    titolo: String::new(),
                    voci: Vec::new(),
                });
            }
            let gruppo = v.gruppi.last_mut().unwrap();
            if gruppo.voci.len() < MAX_VOCI {
                let testo: String = voce.replace('`', "").chars().take(300).collect();
                gruppo.voci.push(testo.trim().to_string());
            }
        }
    }
    for v in &mut elenco {
        v.gruppi.retain(|g| !g.voci.is_empty());
    }
    elenco
}

/// Modalità di aggiornamento integrato del pacchetto in uso:
/// - `automatico`: AppImage, la nuova versione sostituisce il file senza
///   chiedere nulla e diventa attiva al riavvio;
/// - `pacchetto`: .deb o .rpm, l'installazione chiede la password di
///   amministratore, quindi parte solo su richiesta dell'utente;
/// - stringa vuota: nessun aggiornamento integrato (store, compilazione in
///   proprio, Windows e macOS), si apre la pagina di download.
pub fn integrato() -> &'static str {
    if CHIAVE_PUBBLICA.is_none_or(|c| c.trim().is_empty()) {
        return "";
    }
    #[cfg(target_os = "linux")]
    {
        use tauri::utils::{config::BundleType, platform::bundle_type};
        match bundle_type() {
            Some(BundleType::AppImage) if std::env::var_os("APPIMAGE").is_some() => {
                return "automatico";
            }
            Some(BundleType::Deb | BundleType::Rpm) => return "pacchetto",
            _ => {}
        }
    }
    ""
}

/// Scarica e installa l'ultima versione, se più recente di quella in uso.
/// Restituisce la versione installata, oppure `None` se non c'è nulla da fare.
#[cfg(target_os = "linux")]
pub async fn installa(app: tauri::AppHandle) -> Result<Option<String>, String> {
    use tauri_plugin_updater::UpdaterExt;

    if integrato().is_empty() {
        return Err("aggiornamento integrato non disponibile per questa versione".into());
    }
    let chiave = CHIAVE_PUBBLICA.unwrap_or_default().trim();
    let url = URL_MANIFESTO
        .parse()
        .map_err(|e| format!("indirizzo non valido: {e}"))?;
    let aggiornatore = app
        .updater_builder()
        .pubkey(chiave)
        .endpoints(vec![url])
        .and_then(|b| b.build())
        .map_err(|e| format!("aggiornamento non disponibile: {e}"))?;
    let Some(nuova) = aggiornatore
        .check()
        .await
        .map_err(|e| format!("controllo non riuscito: {e}"))?
    else {
        return Ok(None);
    };
    nuova
        .download_and_install(|_, _| {}, || {})
        .await
        .map_err(|e| format!("installazione non riuscita: {e}"))?;
    Ok(Some(nuova.version))
}

/// Su Windows e macOS gli aggiornamenti passano dagli store.
#[cfg(not(target_os = "linux"))]
pub async fn installa(_app: tauri::AppHandle) -> Result<Option<String>, String> {
    Err("aggiornamento integrato non disponibile per questa versione".into())
}

/// Confronta due versioni nella forma `x.y.z` (eventuali suffissi ignorati).
fn piu_recente(a: &str, b: &str) -> bool {
    let numeri = |v: &str| -> Vec<u64> {
        v.split(['-', '+'])
            .next()
            .unwrap_or("")
            .split('.')
            .map(|p| p.parse().unwrap_or(0))
            .collect()
    };
    let (mut x, mut y) = (numeri(a), numeri(b));
    let n = x.len().max(y.len());
    x.resize(n, 0);
    y.resize(n, 0);
    x > y
}

#[cfg(test)]
mod test {
    use super::{novita, piu_recente};

    #[test]
    fn novita_dalla_versione_in_uso() {
        let registro = "# Registro\n\n## 1.5.0 - 2027-01-01\n\n### Aggiunto\n- Uno.\n- File `.msg`.\n\n### Corretto\n- Due.\n\n## 1.4.0\n\n### Aggiunto\n- Tre.\n\n## 1.3.0\n\n### Aggiunto\n- Quattro.\n";
        let n = novita(registro, "1.3.0", "1.5.0");
        assert_eq!(n.len(), 2);
        assert_eq!(n[0].versione, "1.5.0");
        assert_eq!(n[0].gruppi.len(), 2);
        assert_eq!(n[0].gruppi[0].voci, vec!["Uno.", "File .msg."]);
        assert_eq!(n[1].versione, "1.4.0");
        // Versioni non ancora pubblicate nel registro non compaiono.
        assert_eq!(novita(registro, "1.3.0", "1.4.0").len(), 1);
        assert!(novita(registro, "1.5.0", "1.5.0").is_empty());
    }

    #[test]
    fn confronto_versioni() {
        assert!(piu_recente("0.10.0", "0.9.3"));
        assert!(piu_recente("1.0", "0.99.99"));
        assert!(!piu_recente("0.9.0", "0.9.0"));
        assert!(!piu_recente("0.9.0-beta", "0.9.0"));
        assert!(!piu_recente("0.8.9", "0.9.0"));
    }
}
