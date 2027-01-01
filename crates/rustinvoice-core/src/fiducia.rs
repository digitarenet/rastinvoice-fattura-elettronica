// Copyright (c) 2026 Andrea Re - info@digitare.net
// Autore: Andrea Re @ 2026 - info@digitare.net
//
// Catena di certificazione fino a un certificatore accreditato AgID.
//
// L'elenco dei certificatori è la Trusted List italiana pubblicata da AgID
// (vedi `URL_ELENCO_AGID`), che il chiamante scarica e passa al nucleo. La
// lettura dell'elenco e la costruzione della catena usano la libreria
// fatturapa di Luca Cappelletti (licenza MIT); la revoca è nel modulo `revoca`.
//
// Senza elenco (nessuna connessione) la catena risulta "non verificabile".

use chrono::Utc;
use der::Decode;
use fatturapa::signed::{ChainError, SignedError, VerifiedSignature};
use x509_cert::Certificate;

use crate::firma::{Controllo, Esito, Firmatario, FirmatarioGrezzo};

/// Indirizzo ufficiale dell'elenco dei certificatori accreditati (Trusted List AgID).
pub const URL_ELENCO_AGID: &str = "https://eidas.agid.gov.it/TL/TSL-IT.xml";

/// Certificati dei certificatori accreditati, letti dalla Trusted List AgID.
pub struct ElencoCertificatori {
    ancore: Vec<Certificate>,
}

impl ElencoCertificatori {
    /// Legge l'elenco dall'XML della Trusted List.
    pub fn da_xml(xml: &[u8]) -> Result<Self, String> {
        let ancore = fatturapa::trust_list::trust_anchors(xml).map_err(|e| e.to_string())?;
        if ancore.is_empty() {
            return Err("l'elenco non contiene certificatori".to_owned());
        }
        Ok(Self { ancore })
    }

    /// Crea l'elenco da certificati in DER (es. per le prove).
    pub fn da_certificati_der(certificati: &[&[u8]]) -> Result<Self, String> {
        let ancore = certificati
            .iter()
            .map(|d| Certificate::from_der(d).map_err(|e| e.to_string()))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self { ancore })
    }

    /// Numero di certificati dei certificatori.
    pub fn len(&self) -> usize {
        self.ancore.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ancore.is_empty()
    }
}

/// Nome leggibile (CN o, in mancanza, O) di un certificato.
fn nome(c: &Certificate) -> String {
    let s = c.tbs_certificate().subject();
    let valore = |oid: &str| {
        s.iter()
            .find(|a| a.oid.to_string() == oid)
            .map(|a| String::from_utf8_lossy(a.value.value()).into_owned())
    };
    valore("2.5.4.3")
        .or_else(|| valore("2.5.4.10"))
        .unwrap_or_else(|| s.to_string())
}

/// Esito della catena per un livello di busta.
fn esito_catena(r: &Result<VerifiedSignature, SignedError>) -> Controllo {
    use Esito::{NonValida, NonVerificabile};
    match r {
        Ok(v) => {
            let ancora = v.chain().last().map(nome).unwrap_or_default();
            Controllo::nuovo(
                Esito::Valida,
                format!("certificato rilasciato da un certificatore accreditato AgID ({ancora})"),
            )
        }
        Err(SignedError::Chain(e)) => match e {
            ChainError::IssuerNotInStore => Controllo::nuovo(
                NonValida,
                "il certificato non è stato rilasciato da un certificatore accreditato AgID",
            ),
            ChainError::InvalidSignature => {
                Controllo::nuovo(NonValida, "la catena di certificazione non è valida")
            }
            ChainError::Expired => Controllo::nuovo(
                NonValida,
                "un certificato della catena era scaduto alla data della firma",
            ),
            ChainError::NotYetValid => Controllo::nuovo(
                NonValida,
                "un certificato della catena non era ancora valido alla data della firma",
            ),
            ChainError::NotAca | ChainError::PathLengthExceeded => Controllo::nuovo(
                NonValida,
                "la catena contiene un certificato non abilitato a rilasciare certificati",
            ),
            ChainError::CaSigner => Controllo::nuovo(
                NonValida,
                "il documento è firmato con il certificato di un certificatore",
            ),
            ChainError::ExtendedKeyUsage => Controllo::nuovo(
                NonValida,
                "il certificato non è abilitato alla firma di documenti",
            ),
            ChainError::UnsupportedAlgorithm(_) | ChainError::Other(_) => Controllo::nuovo(
                NonVerificabile,
                "catena di certificazione con algoritmi o strutture non supportati",
            ),
        },
        Err(SignedError::KeyUsage) => Controllo::nuovo(
            NonValida,
            "il certificato non è abilitato alla firma",
        ),
        Err(SignedError::SigningCertificateMismatch) => Controllo::nuovo(
            NonValida,
            "la firma non indica il certificato con cui è stata apposta",
        ),
        Err(_) => Controllo::nuovo(
            NonVerificabile,
            "catena di certificazione non verificabile con questo tipo di firma",
        ),
    }
}

/// Cerca l'emittente di `cert` tra i certificati noti.
fn emittente<'a>(cert: &Certificate, noti: &'a [Certificate]) -> Option<&'a Certificate> {
    let atteso = cert.tbs_certificate().issuer();
    noti.iter()
        .find(|c| c.tbs_certificate().subject() == atteso)
        .or_else(|| {
            let testo = atteso.to_string();
            noti.iter()
                .find(|c| c.tbs_certificate().subject().to_string() == testo)
        })
}

pub(crate) fn verifica(
    byte: &[u8],
    grezzi: Vec<FirmatarioGrezzo>,
    elenco: Option<&ElencoCertificatori>,
    scarica_crl: &mut dyn FnMut(&str) -> Option<Vec<u8>>,
) -> Vec<Firmatario> {
    let adesso = Utc::now();
    // Byte di ciascun livello: il primo è il file, gli altri il contenuto del precedente.
    let livelli = crate::p7m::livelli(byte).unwrap_or_default();
    let mut catene: Vec<Option<Result<VerifiedSignature, SignedError>>> =
        (0..livelli.len()).map(|_| None).collect();

    let mut out = Vec::with_capacity(grezzi.len());
    for g in grezzi {
        let mut f = g.firmatario;
        if f.esito != Esito::Valida {
            let motivo = "controllo non eseguito: la firma non è integra";
            f.catena = Some(Controllo::nuovo(Esito::NonVerificabile, motivo));
            f.revoca = Some(Controllo::nuovo(Esito::NonVerificabile, motivo));
            out.push(f);
            continue;
        }
        let Some(cert) = g
            .certificato
            .as_deref()
            .and_then(|d| Certificate::from_der(d).ok())
        else {
            let motivo = "certificato del firmatario illeggibile";
            f.catena = Some(Controllo::nuovo(Esito::NonVerificabile, motivo));
            f.revoca = Some(Controllo::nuovo(Esito::NonVerificabile, motivo));
            out.push(f);
            continue;
        };
        let mut noti: Vec<Certificate> = g
            .certificati
            .iter()
            .filter_map(|d| Certificate::from_der(d).ok())
            .collect();

        // Catena: una verifica per livello, condivisa dai suoi firmatari.
        let autofirmato = cert.tbs_certificate().issuer() == cert.tbs_certificate().subject();
        let catena = match elenco {
            _ if autofirmato => Controllo::nuovo(
                Esito::NonValida,
                "certificato autofirmato: non è stato rilasciato da un certificatore accreditato AgID",
            ),
            None => Controllo::nuovo(
                Esito::NonVerificabile,
                "elenco dei certificatori accreditati AgID non disponibile (nessuna connessione a Internet?)",
            ),
            Some(e) => {
                let i = g.indice_livello;
                let r = catene.get_mut(i).map(|c| {
                    c.get_or_insert_with(|| {
                        let dati: &[u8] = if i == 0 {
                            byte
                        } else {
                            &livelli[i - 1].contenuto
                        };
                        fatturapa::signed::verify(dati, &e.ancore, Some(jiff::Timestamp::now()))
                    })
                });
                match r {
                    Some(r) => {
                        if let Ok(v) = r {
                            noti.extend(v.chain().iter().cloned());
                        }
                        esito_catena(r)
                    }
                    None => Controllo::nuovo(
                        Esito::NonVerificabile,
                        "struttura della busta non supportata",
                    ),
                }
            }
        };
        if let Some(e) = elenco {
            noti.extend(e.ancore.iter().cloned());
        }

        // Revoca: solo se la catena non è già stata giudicata non valida.
        let revoca = if catena.esito == Esito::NonValida {
            Controllo::nuovo(
                Esito::NonVerificabile,
                "controllo non eseguito: il certificatore non è attendibile",
            )
        } else {
            match emittente(&cert, &noti) {
                Some(em) => crate::revoca::controlla(&cert, em, &f.data_firma, scarica_crl, adesso),
                None => Controllo::nuovo(
                    Esito::NonVerificabile,
                    "certificato del certificatore non disponibile",
                ),
            }
        };
        f.catena = Some(catena);
        f.revoca = Some(revoca);
        out.push(f);
    }
    out
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::firma::verifica_completa;

    // PKI di prova creata con OpenSSL: una CA (ca.der) che rilascia due
    // certificati di firma con CRL su http://crl.esempio.invalid/ca.crl;
    // "revocato" compare in revocati.der, revocato prima della firma.
    const CA: &[u8] = include_bytes!("../tests/dati/fiducia/ca.der");
    const BUONO: &[u8] = include_bytes!("../tests/dati/fiducia/buono.p7m");
    const REVOCATO: &[u8] = include_bytes!("../tests/dati/fiducia/revocato.p7m");
    const CRL_VUOTA: &[u8] = include_bytes!("../tests/dati/fiducia/vuota.der");
    const CRL_REVOCATI: &[u8] = include_bytes!("../tests/dati/fiducia/revocati.der");
    const CRL_PARTIZIONATA: &[u8] = include_bytes!("../tests/dati/fiducia/partizionata.der");
    const RSA_P7M: &[u8] = include_bytes!("../tests/dati/firma_rsa.xml.p7m");

    fn elenco() -> ElencoCertificatori {
        ElencoCertificatori::da_certificati_der(&[CA]).unwrap()
    }

    #[test]
    fn catena_e_revoca_valide() {
        let v = verifica_completa(BUONO, Some(&elenco()), &mut |u| {
            assert_eq!(u, "http://crl.esempio.invalid/ca.crl");
            Some(CRL_REVOCATI.to_vec())
        });
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].esito, Esito::Valida, "{}", v[0].dettaglio);
        let c = v[0].catena.as_ref().unwrap();
        assert_eq!(c.esito, Esito::Valida, "{}", c.dettaglio);
        assert!(c.dettaglio.contains("CA di Prova Qualificata"));
        let r = v[0].revoca.as_ref().unwrap();
        assert_eq!(r.esito, Esito::Valida, "{}", r.dettaglio);
    }

    #[test]
    fn certificato_revocato() {
        let v = verifica_completa(REVOCATO, Some(&elenco()), &mut |_| Some(CRL_REVOCATI.to_vec()));
        let r = v[0].revoca.as_ref().unwrap();
        assert_eq!(r.esito, Esito::NonValida, "{}", r.dettaglio);
        assert!(r.dettaglio.contains("revocato"));
        // Con una CRL precedente alla revoca il certificato risulta in regola.
        let v = verifica_completa(REVOCATO, Some(&elenco()), &mut |_| Some(CRL_VUOTA.to_vec()));
        assert_eq!(v[0].revoca.as_ref().unwrap().esito, Esito::Valida);
    }

    #[test]
    fn crl_partizionata() {
        // CRL con punto di emissione critico, come quelle dei certificatori reali.
        let v = verifica_completa(BUONO, Some(&elenco()), &mut |_| Some(CRL_PARTIZIONATA.to_vec()));
        assert_eq!(v[0].revoca.as_ref().unwrap().esito, Esito::Valida);
        let v = verifica_completa(REVOCATO, Some(&elenco()), &mut |_| Some(CRL_PARTIZIONATA.to_vec()));
        assert_eq!(v[0].revoca.as_ref().unwrap().esito, Esito::NonValida);
    }

    #[test]
    fn senza_rete_non_verificabile() {
        let v = verifica_completa(BUONO, None, &mut |_| None);
        assert_eq!(v[0].esito, Esito::Valida);
        assert_eq!(v[0].catena.as_ref().unwrap().esito, Esito::NonVerificabile);
        assert_eq!(v[0].revoca.as_ref().unwrap().esito, Esito::NonVerificabile);
        // Con l'elenco ma senza CRL raggiungibile.
        let v = verifica_completa(BUONO, Some(&elenco()), &mut |_| None);
        assert_eq!(v[0].catena.as_ref().unwrap().esito, Esito::Valida);
        let r = v[0].revoca.as_ref().unwrap();
        assert_eq!(r.esito, Esito::NonVerificabile);
        assert!(r.dettaglio.contains("non raggiungibile"));
    }

    #[test]
    fn crl_non_autentica() {
        // Una CRL qualsiasi (qui il certificato della CA) non vale come risposta.
        let v = verifica_completa(BUONO, Some(&elenco()), &mut |_| Some(CA.to_vec()));
        assert_eq!(v[0].revoca.as_ref().unwrap().esito, Esito::NonVerificabile);
    }

    #[test]
    fn certificatore_non_accreditato() {
        // Certificato autofirmato: non riconducibile all'elenco.
        let v = verifica_completa(RSA_P7M, Some(&elenco()), &mut |_| None);
        assert_eq!(v[0].esito, Esito::Valida);
        let c = v[0].catena.as_ref().unwrap();
        assert_eq!(c.esito, Esito::NonValida, "{}", c.dettaglio);
    }

    #[test]
    fn scadenza_crl() {
        let d = crate::revoca::crl_valida_fino(CRL_VUOTA).unwrap();
        assert!(d > Utc::now());
    }
}
