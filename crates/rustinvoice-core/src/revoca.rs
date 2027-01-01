// Copyright (c) 2026 Andrea Re - info@digitare.net
// Autore: Andrea Re @ 2026 - info@digitare.net
//
// Stato di revoca del certificato del firmatario tramite le CRL pubblicate
// dal certificatore (RFC 5280 §5).
//
// Le CRL si leggono dagli indirizzi indicati nel certificato (estensione
// CRL Distribution Points) con la funzione di scaricamento passata dal
// chiamante: il nucleo non accede alla rete. Senza CRL raggiungibile, o con
// una CRL scaduta, l'esito è "non verificabile", mai "non valido".
//
// L'impostazione (CRL più recente dell'emittente, verifica della sua firma,
// confronto del seriale) segue il modulo `revocation` della libreria
// postacert di Luca Cappelletti (licenza MIT).

use chrono::{DateTime, NaiveDateTime, Utc};
use der::{Decode, Encode};
use x509_cert::crl::CertificateList;
use x509_cert::ext::pkix::name::{DistributionPointName, GeneralName};
use x509_cert::ext::pkix::CrlDistributionPoints;
use x509_cert::time::Time;
use x509_cert::Certificate;

use crate::firma::{verifica_firma_der, Controllo, Esito};

/// OID id-ce-cRLReasons: motivo della revoca.
const OID_MOTIVO: &str = "2.5.29.21";
/// Codice del motivo "certificateHold": certificato sospeso.
const MOTIVO_SOSPESO: u8 = 6;

/// Indirizzi HTTP delle CRL indicati nel certificato.
pub(crate) fn indirizzi_crl(cert: &Certificate) -> Vec<String> {
    let Ok(Some((_, punti))) = cert.tbs_certificate().get_extension::<CrlDistributionPoints>()
    else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for p in punti.0 {
        if let Some(DistributionPointName::FullName(nomi)) = p.distribution_point {
            for n in nomi {
                if let GeneralName::UniformResourceIdentifier(u) = n {
                    let u = u.as_str().to_owned();
                    let minuscolo = u.to_ascii_lowercase();
                    if (minuscolo.starts_with("http://") || minuscolo.starts_with("https://"))
                        && !out.contains(&u)
                    {
                        out.push(u);
                    }
                }
            }
        }
    }
    out
}

/// Data di prossimo aggiornamento di una CRL, per la cache del chiamante.
pub fn crl_valida_fino(byte: &[u8]) -> Option<DateTime<Utc>> {
    let crl = leggi_crl(byte)?;
    crl.tbs_cert_list.next_update.map(data)
}

fn leggi_crl(byte: &[u8]) -> Option<CertificateList> {
    if let Ok(c) = CertificateList::from_der(byte) {
        return Some(c);
    }
    // Alcuni certificatori pubblicano la CRL in formato PEM.
    let testo = std::str::from_utf8(byte).ok()?;
    if !testo.contains("-----BEGIN") {
        return None;
    }
    let corpo: String = testo
        .lines()
        .filter(|r| !r.trim_start().starts_with("-----"))
        .collect();
    let der = crate::parser::decodifica_base64(&corpo)?;
    CertificateList::from_der(&der).ok()
}

fn data(t: Time) -> DateTime<Utc> {
    let s = t.to_unix_duration().as_secs();
    DateTime::from_timestamp(i64::try_from(s).unwrap_or(i64::MAX), 0).unwrap_or_default()
}

fn giorno(d: DateTime<Utc>) -> String {
    d.format("%d/%m/%Y").to_string()
}

/// OID delle estensioni delle CRL trattate in modo particolare.
const OID_PUNTO_EMISSIONE: &str = "2.5.29.28";
const OID_CRL_DELTA: &str = "2.5.29.27";
const OID_SCADUTI_IN_CRL: &str = "2.5.29.60";

/// Vero se il punto di emissione (CRL partizionata) riguarda l'indirizzo da
/// cui è stata scaricata e i certificati degli utenti per ogni motivo.
fn punto_emissione_compatibile(e: &x509_cert::ext::Extension, url: &str) -> bool {
    use x509_cert::ext::pkix::crl::dp::IssuingDistributionPoint;
    let Ok(idp) = IssuingDistributionPoint::from_der(e.extn_value.as_bytes()) else {
        return false;
    };
    if idp.only_contains_ca_certs || idp.only_some_reasons.is_some() || idp.indirect_crl {
        return false;
    }
    match idp.distribution_point {
        None => true,
        Some(DistributionPointName::FullName(nomi)) => nomi.iter().any(|n| {
            matches!(n, GeneralName::UniformResourceIdentifier(u)
                if u.as_str().eq_ignore_ascii_case(url))
        }),
        Some(_) => false,
    }
}

/// Vero se nessuna estensione è critica o cambia ciò che la CRL copre, a parte
/// un punto di emissione compatibile con `url`.
fn estensioni_gestite(estensioni: Option<&[x509_cert::ext::Extension]>, url: &str) -> bool {
    estensioni.unwrap_or_default().iter().all(|e| {
        match e.extn_id.to_string().as_str() {
            OID_PUNTO_EMISSIONE => punto_emissione_compatibile(e, url),
            OID_CRL_DELTA => false,
            _ => !e.critical,
        }
    })
}

/// Data da cui la CRL riporta anche i certificati scaduti (ExpiredCertsOnCRL).
fn scaduti_riportati_dal(crl: &CertificateList) -> Option<DateTime<Utc>> {
    let e = crl
        .tbs_cert_list
        .crl_extensions
        .iter()
        .flatten()
        .find(|e| e.extn_id.to_string() == OID_SCADUTI_IN_CRL)?;
    let t = der::asn1::GeneralizedTime::from_der(e.extn_value.as_bytes()).ok()?;
    Some(data(Time::GeneralTime(t)))
}

/// Verifica che la CRL sia dell'emittente, firmata con la sua chiave, e che
/// non abbia estensioni che ne limitano la portata in modo non gestito.
fn autentica(crl: &CertificateList, emittente: &Certificate, url: &str) -> bool {
    if crl.tbs_cert_list.issuer != *emittente.tbs_certificate().subject()
        || crl.tbs_cert_list.signature != crl.signature_algorithm
    {
        return false;
    }
    // Se l'emittente dichiara gli usi della chiave, deve poter firmare CRL.
    let firma_crl = emittente
        .tbs_certificate()
        .get_extension::<x509_cert::ext::pkix::KeyUsage>()
        .is_ok_and(|u| u.is_none_or(|(_, u)| u.crl_sign()));
    let gestita = estensioni_gestite(crl.tbs_cert_list.crl_extensions.as_deref(), url)
        && crl
            .tbs_cert_list
            .revoked_certificates
            .iter()
            .flatten()
            .all(|r| estensioni_gestite(r.crl_entry_extensions.as_deref(), url));
    if !firma_crl || !gestita {
        return false;
    }
    let (Ok(spki), Ok(tbs)) = (
        emittente.tbs_certificate().subject_public_key_info().to_der(),
        crl.tbs_cert_list.to_der(),
    ) else {
        return false;
    };
    let Some(firma) = crl.signature.as_bytes() else {
        return false;
    };
    let oid = crl.signature_algorithm.oid;
    verifica_firma_der(&spki, oid.as_bytes(), &tbs, firma) == Ok(true)
}

/// Controlla lo stato di revoca di `cert`, rilasciato da `emittente`.
///
/// `data_firma` è la data di firma dichiarata nella busta ("AAAA-MM-GG hh:mm:ss"
/// UTC, vuota se assente).
pub(crate) fn controlla(
    cert: &Certificate,
    emittente: &Certificate,
    data_firma: &str,
    scarica: &mut dyn FnMut(&str) -> Option<Vec<u8>>,
    adesso: DateTime<Utc>,
) -> Controllo {
    let indirizzi = indirizzi_crl(cert);
    if indirizzi.is_empty() {
        return Controllo::nuovo(
            Esito::NonVerificabile,
            "il certificato non indica dove è pubblicato l'elenco dei certificati revocati",
        );
    }
    let firmato_il = NaiveDateTime::parse_from_str(data_firma, "%Y-%m-%d %H:%M:%S")
        .ok()
        .map(|d| d.and_utc());

    // Si tiene la CRL autentica più recente tra quelle raggiungibili.
    let mut migliore: Option<CertificateList> = None;
    let mut raggiunta = false;
    let mut non_autentica = false;
    for url in &indirizzi {
        let Some(byte) = scarica(url) else {
            continue;
        };
        raggiunta = true;
        let Some(crl) = leggi_crl(&byte) else {
            non_autentica = true;
            continue;
        };
        if !autentica(&crl, emittente, url) {
            non_autentica = true;
            continue;
        }
        let piu_recente = migliore.as_ref().is_none_or(|m| {
            crl.tbs_cert_list.this_update.to_unix_duration()
                > m.tbs_cert_list.this_update.to_unix_duration()
        });
        if piu_recente {
            migliore = Some(crl);
        }
    }
    let Some(crl) = migliore else {
        return Controllo::nuovo(
            Esito::NonVerificabile,
            if !raggiunta {
                "elenco dei certificati revocati non raggiungibile (nessuna connessione a Internet?)"
            } else if non_autentica {
                "l'elenco dei certificati revocati scaricato non è autentico o è illeggibile"
            } else {
                "elenco dei certificati revocati non disponibile"
            },
        );
    };

    let emessa = data(crl.tbs_cert_list.this_update);
    let seriale = cert.tbs_certificate().serial_number();
    let voce = crl
        .tbs_cert_list
        .revoked_certificates
        .iter()
        .flatten()
        .find(|r| r.serial_number == *seriale);
    if let Some(v) = voce {
        let revocato_il = data(v.revocation_date);
        let sospeso = v.crl_entry_extensions.iter().flatten().any(|e| {
            e.extn_id.to_string() == OID_MOTIVO
                && e.extn_value.as_bytes().last() == Some(&MOTIVO_SOSPESO)
        });
        let stato = if sospeso { "sospeso" } else { "revocato" };
        return match firmato_il {
            Some(f) if revocato_il > f => Controllo::nuovo(
                Esito::NonVerificabile,
                format!(
                    "certificato {stato} il {}, dopo la data di firma dichiarata: senza marca temporale non si può stabilire se la firma sia precedente",
                    giorno(revocato_il)
                ),
            ),
            _ => Controllo::nuovo(
                Esito::NonValida,
                format!("certificato {stato} il {}", giorno(revocato_il)),
            ),
        };
    }

    let scaduta = crl
        .tbs_cert_list
        .next_update
        .map(data)
        .is_some_and(|p| p < adesso);
    if scaduta {
        return Controllo::nuovo(
            Esito::NonVerificabile,
            format!(
                "l'elenco dei certificati revocati disponibile non è aggiornato (emesso il {})",
                giorno(emessa)
            ),
        );
    }
    // Dopo la scadenza i certificati escono dalle CRL: non si può più dire.
    let scadenza = data(cert.tbs_certificate().validity().not_after);
    let scaduti_riportati = scaduti_riportati_dal(&crl).is_some_and(|dal| dal <= scadenza);
    if scadenza < adesso && !scaduti_riportati {
        return Controllo::nuovo(
            Esito::NonVerificabile,
            format!(
                "certificato scaduto il {}: l'elenco dei certificati revocati non lo riporta più",
                giorno(scadenza)
            ),
        );
    }
    Controllo::nuovo(
        Esito::Valida,
        format!(
            "certificato non revocato (elenco del certificatore del {})",
            giorno(emessa)
        ),
    )
}
