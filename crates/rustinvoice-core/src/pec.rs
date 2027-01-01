// Copyright (c) 2026 Andrea Re - info@digitare.net
// Autore: Andrea Re @ 2026 - info@digitare.net
//
// Verifica della firma del gestore sulle email PEC (posta elettronica
// certificata) da cui sono state estratte le fatture.
//
// Usa la libreria postacert di Luca Cappelletti (licenza MIT): firma del
// gestore, certificato rilasciato dalle CA AgID per i gestori PEC, indirizzo
// del mittente e revoca tramite CRL. Le CRL si ottengono dalla funzione del
// chiamante; senza rete l'esito è "non verificabile".

use chrono::{DateTime, Utc};
use der::Decode;
use postacert::{Error, Message, SignatureError};
use serde::Serialize;
use x509_cert::Certificate;

use crate::firma::Esito;

/// Esito della verifica di una PEC.
#[derive(Debug, Clone, Serialize)]
pub struct EsitoPec {
    pub esito: Esito,
    pub dettaglio: String,
    /// Gestore PEC che ha firmato il messaggio (se la firma è verificata).
    pub gestore: String,
    /// Oggetto originale del messaggio, senza il prefisso del gestore.
    pub oggetto: String,
}

/// Verifica una PEC con le CA AgID dei gestori. `None` se il messaggio non è una PEC.
pub fn verifica(eml: &[u8], scarica_crl: &mut dyn FnMut(&str) -> Option<Vec<u8>>) -> Option<EsitoPec> {
    let data = data_messaggio(eml).unwrap_or_else(Utc::now);
    verifica_con(eml, postacert::AGID_PROVIDER_CAS, Vec::new(), scarica_crl, data)
}

/// Data dell'intestazione `Date` del messaggio.
fn data_messaggio(eml: &[u8]) -> Option<DateTime<Utc>> {
    let fine = eml
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .or_else(|| eml.windows(2).position(|w| w == b"\n\n"))
        .unwrap_or(eml.len());
    let intestazioni = String::from_utf8_lossy(&eml[..fine]);
    let riga = intestazioni
        .lines()
        .find(|r| r.len() > 5 && r[..5].eq_ignore_ascii_case("date:"))?;
    DateTime::parse_from_rfc2822(riga[5..].trim())
        .ok()
        .map(|d| d.with_timezone(&Utc))
}

fn nome_gestore(der: &[u8]) -> String {
    let Ok(c) = Certificate::from_der(der) else {
        return String::new();
    };
    let s = c.tbs_certificate().subject();
    let valore = |oid: &str| {
        s.iter()
            .find(|a| a.oid.to_string() == oid)
            .map(|a| String::from_utf8_lossy(a.value.value()).into_owned())
    };
    valore("2.5.4.10")
        .or_else(|| valore("2.5.4.3"))
        .unwrap_or_default()
}

fn messaggio_errore(e: &SignatureError) -> (Esito, String) {
    use Esito::{NonValida, NonVerificabile};
    let (esito, testo) = match e {
        SignatureError::ContentChanged | SignatureError::BadSignature => {
            (NonValida, "il messaggio è stato modificato dopo la firma del gestore")
        }
        SignatureError::UnknownIssuer => (
            NonValida,
            "il messaggio non è firmato da un gestore PEC accreditato AgID",
        ),
        SignatureError::SenderMismatch => (
            NonValida,
            "il mittente non corrisponde al certificato del gestore",
        ),
        SignatureError::NotForEmail
        | SignatureError::NotForSigning
        | SignatureError::OutsideNameConstraints => (
            NonValida,
            "il certificato del gestore non è abilitato a firmare questo messaggio",
        ),
        SignatureError::Expired => (
            NonVerificabile,
            "il certificato del gestore era scaduto alla data del messaggio",
        ),
        SignatureError::NotYetValid => (
            NonValida,
            "il certificato del gestore non era ancora valido alla data del messaggio",
        ),
        SignatureError::Revoked { revoked_at } => {
            return (
                NonValida,
                format!(
                    "il certificato del gestore è stato revocato il {}",
                    revoked_at.strftime("%d/%m/%Y")
                ),
            )
        }
        SignatureError::NoUsableCrl { .. } => (
            NonVerificabile,
            "stato di revoca del certificato del gestore non verificabile",
        ),
        SignatureError::InvalidCrl => (
            NonVerificabile,
            "l'elenco dei certificati revocati del gestore non è valido",
        ),
        _ => (
            NonVerificabile,
            "firma del gestore con algoritmi o strutture non supportati",
        ),
    };
    (esito, testo.to_owned())
}

pub(crate) fn verifica_con(
    eml: &[u8],
    ancore: &[&[u8]],
    mut crl: Vec<Vec<u8>>,
    scarica_crl: &mut dyn FnMut(&str) -> Option<Vec<u8>>,
    data: DateTime<Utc>,
) -> Option<EsitoPec> {
    let messaggio = match Message::parse(eml) {
        Ok(m) => m,
        Err(Error::NotPec) => return None,
        Err(_) => {
            return Some(EsitoPec {
                esito: Esito::NonVerificabile,
                dettaglio: "messaggio PEC illeggibile".to_owned(),
                gestore: String::new(),
                oggetto: String::new(),
            })
        }
    };
    let mut r = EsitoPec {
        esito: Esito::NonVerificabile,
        dettaglio: String::new(),
        gestore: String::new(),
        oggetto: messaggio.subject().to_owned(),
    };
    let at = jiff::Timestamp::from_second(data.timestamp()).unwrap_or_else(|_| jiff::Timestamp::now());
    // Primo tentativo con le CRL già note: la libreria indica dove scaricare le altre.
    for tentativo in 0..2 {
        let riferimenti: Vec<&[u8]> = crl.iter().map(Vec::as_slice).collect();
        match messaggio.verify(ancore, &riferimenti, at) {
            Ok(v) => {
                r.esito = Esito::Valida;
                r.gestore = nome_gestore(v.signature().signer_certificate());
                r.dettaglio = "firma del gestore PEC valida: il messaggio non è stato modificato"
                    .to_owned();
                return Some(r);
            }
            Err(Error::Signature(SignatureError::NoUsableCrl { urls })) if tentativo == 0 => {
                let nuove: Vec<Vec<u8>> = urls.iter().filter_map(|u| scarica_crl(u)).collect();
                if nuove.is_empty() {
                    r.dettaglio = "elenco dei certificati revocati del gestore non raggiungibile (nessuna connessione a Internet?)".to_owned();
                    return Some(r);
                }
                crl.extend(nuove);
            }
            Err(Error::Signature(e)) => {
                (r.esito, r.dettaglio) = messaggio_errore(&e);
                return Some(r);
            }
            Err(Error::NotSigned) => {
                r.esito = Esito::NonValida;
                r.dettaglio = "messaggio senza firma del gestore PEC".to_owned();
                return Some(r);
            }
            Err(_) => {
                r.dettaglio = "firma del gestore non verificabile".to_owned();
                return Some(r);
            }
        }
    }
    r.dettaglio = "stato di revoca del certificato del gestore non verificabile".to_owned();
    Some(r)
}

#[cfg(test)]
mod test {
    use super::*;

    // Messaggio, CA e CRL di prova della libreria postacert (licenza MIT).
    const PEC: &[u8] = include_bytes!("../tests/dati/pec/transport.eml");
    const CA: &[u8] = include_bytes!("../tests/dati/pec/agid-like.der");
    const CRL: &[u8] = include_bytes!("../tests/dati/pec/current.der");
    const CRL_REVOCATI: &[u8] = include_bytes!("../tests/dati/pec/revoked.der");

    /// Data di verifica compresa nella validità dei certificati di prova.
    fn data() -> DateTime<Utc> {
        "2030-01-01T00:00:00Z".parse().unwrap()
    }

    #[test]
    fn data_dall_intestazione() {
        assert_eq!(
            data_messaggio(PEC).unwrap().to_rfc3339(),
            "2026-11-08T09:15:00+00:00"
        );
    }

    #[test]
    fn pec_valida() {
        let r = verifica_con(PEC, &[CA], vec![CRL.to_vec()], &mut |_| None, data()).unwrap();
        assert_eq!(r.esito, Esito::Valida, "{}", r.dettaglio);
        assert_eq!(r.oggetto, "Invio fattura 00012");
    }

    #[test]
    fn pec_revocata() {
        let r = verifica_con(PEC, &[CA], vec![CRL_REVOCATI.to_vec()], &mut |_| None, data()).unwrap();
        assert_eq!(r.esito, Esito::NonValida, "{}", r.dettaglio);
        assert!(r.dettaglio.contains("revocato"));
    }

    #[test]
    fn pec_senza_rete() {
        let r = verifica_con(PEC, &[CA], Vec::new(), &mut |_| None, data()).unwrap();
        assert_eq!(r.esito, Esito::NonVerificabile, "{}", r.dettaglio);
    }

    #[test]
    fn gestore_non_accreditato() {
        let r = verifica_con(PEC, postacert::AGID_PROVIDER_CAS, Vec::new(), &mut |_| None, data()).unwrap();
        assert_eq!(r.esito, Esito::NonValida, "{}", r.dettaglio);
        assert!(r.dettaglio.contains("accreditato"));
    }

    #[test]
    fn email_normale() {
        let eml = b"From: a@b.it\r\nSubject: ciao\r\n\r\ntesto\r\n";
        assert!(verifica(eml, &mut |_| None).is_none());
    }

    #[test]
    fn pec_alterata() {
        // Si cambia una lettera del testo firmato dal gestore.
        let mut b = PEC.to_vec();
        let inizio = b.windows(14).position(|w| w == b"indirizzato a:").unwrap();
        b[inizio] = b'I';
        let r = verifica_con(&b, &[CA], vec![CRL.to_vec()], &mut |_| None, data()).unwrap();
        assert_eq!(r.esito, Esito::NonValida, "{}", r.dettaglio);
        assert!(r.dettaglio.contains("modificato"));
    }
}
