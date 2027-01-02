<!-- Copyright (c) 2026 Andrea Re - info@digitare.net - Autore: Andrea Re @ 2026 - info@digitare.net -->

# Scheda del Mac App Store

Testi pronti da incollare in App Store Connect, campo per campo, nell'ordine delle pagine. Tra parentesi il
limite di caratteri di Apple.

## Informazioni sull'app

**Nome** (30)

```
RastInvoice
```

**Sottotitolo** (30)

```
Visualizzatore fatture XML P7M
```

**Categoria principale:** Economia. **Categoria secondaria:** Produttività.

**Classificazione per età:** rispondere "No" a tutte le domande del questionario (risultato 4+).

**Diritti sui contenuti:** l'app non contiene né mostra contenuti di terzi protetti da diritti.

## Prezzi e disponibilità

- Prezzo: fascia da **2,99 €**.
- Disponibilità: tutti i paesi, oppure solo Italia (l'app è solo in italiano e per le fatture italiane).

## Privacy dell'app

- **URL dell'informativa sulla privacy:**

  ```
  https://www.rastinvoice.it/privacy.html
  ```

- URL delle scelte sulla privacy: lasciare vuoto.
- Questionario sulla raccolta dei dati: **"No, non raccogliamo dati da questa app"**.

## Versione 1.5.0 (pagina della versione macOS)

**Testo promozionale** (170, si può cambiare in ogni momento senza nuova revisione)

```
Apri, controlla e stampa le fatture elettroniche XML, P7M, ZIP e PEC. Archivio di emesse e ricevute con ricerca, rubrica e statistiche.
```

**Descrizione** (4000)

```
RastInvoice è un visualizzatore open source di fatture elettroniche italiane, emesse e ricevute: apre la fattura elettronica in formato XML o P7M (FatturaPA, fattura PA e fattura tra privati) e la mostra in modo leggibile, pronta da stampare o salvare in PDF.
Le fatture restano sul tuo Mac e i file originali non vengono mai modificati.

APRE TUTTI I FORMATI
• Fatture ordinarie, verso la Pubblica Amministrazione e semplificate (specifiche FatturaPA 1.10)
• File XML e file firmati P7M, anche in base64 o con più firme
• Archivi ZIP, email PEC e messaggi Outlook .msg, letti al loro interno senza estrarli
• Cartelle intere, anche su dischi di rete o NAS

FATTURE CHIARE
• Vista moderna, compatta e leggibile, con ingrandimento
• Vista con il foglio di stile ufficiale AssoSoftware
• Allegati (PDF, immagini, Word, Excel) visibili senza uscire dal programma
• Stampa e salvataggio in PDF con lo stile che preferisci

CONTROLLI
• Verifica della firma digitale, del certificatore accreditato AgID e della revoca del certificato
• Verifica della firma del gestore sulle email PEC
• Controllo di totali, IVA, partite IVA, codici fiscali e IBAN, con i codici di errore del Sistema di Interscambio
• Ricevute e notifiche SdI collegate alla fattura a cui si riferiscono

ARCHIVIO ORDINATO
• Fatture ricevute ed emesse separate in automatico
• Ricerca per numero, soggetto, partita IVA, descrizione o importo
• Rubrica di clienti e fornitori con totali per anno
• Statistiche su fatturato, acquisti, IVA per mese e trimestre, ritenute e imposta di bollo
• Esportazione dell'elenco in CSV

ACCESSIBILE
L'interfaccia segue il design system di Designers Italia ed è progettata secondo le WCAG 2.1 livello AA: uso completo da tastiera, contrasti adeguati e ingrandimento fino al 200%.

REQUISITI
macOS 11 Big Sur o successivo, su Mac con processore Intel o Apple Silicon.

Licenza EUPL-1.2. Codice sorgente: https://github.com/digitarenet/rastinvoice-fattura-elettronica
```

**Parole chiave** (100, separate da virgola senza spazi; nome e sottotitolo sono già indicizzati)

```
fattura,elettronica,fatturapa,pa,p7m,xml,pdf,lettore,visualizza,sdi,pec,fornitori,cassetto,fiscale
```

**URL di assistenza**

```
https://www.rastinvoice.it/#contatti
```

**URL di marketing** (facoltativo)

```
https://www.rastinvoice.it
```

**Copyright**

```
2027 Andrea Re
```

**Novità di questa versione** (4000; per la prima versione Apple non la mostra, ma si può compilare)

```
Prima versione sul Mac App Store.
• Specifiche FatturaPA 1.10, con il nuovo regime fiscale RF21
• PDF della fattura anche con lo stile AssoSoftware
• Verifica del certificatore accreditato e della revoca delle firme
• Fatture allegate ai messaggi Outlook .msg, comprese le PEC
• Nuove statistiche su IVA per periodo, ritenute e imposta di bollo
```

**Schermate:** le 6 immagini di `target/schermate-mac-app-store` (2880×1800), in quest'ordine, con le
didascalie di [`../testi.md`](../testi.md#didascalie-delle-schermate-fino-a-200-caratteri):
`documenti`, `assosoftware`, `allegato`, `rubrica`, `statistiche`, `notifiche`.

**Build:** quella caricata con Transporter (`RastInvoice_1.5.0_universale.pkg`).

## Informazioni per la revisione dell'app

- **Accesso richiesto:** no (l'app non ha account).
- **Contatto:** nome, cognome, telefono ed email di Andrea Re.
- **Note per il revisore:**

  ```
  RastInvoice is a viewer for Italian electronic invoices (FatturaPA). It does not require an account.
  To test it, download a sample invoice from the Italian Revenue Agency, for example
  https://www.fatturapa.gov.it/it/norme-e-regole/documentazione-fattura-elettronica/formato-fatturapa/
  (section "Esempi di file FatturaPA"), then use "Apri file" (Cmd+O) or drag the XML file onto the window.
  Printing and PDF export are in the toolbar of the invoice preview.
  Online signature checks (AgID trusted list and certificate revocation lists) run only after the user's
  consent and download only public lists; no user data is collected or sent.
  ```

- **Allegato:** facoltativo; si può allegare uno degli esempi ufficiali di fattura in XML.

## Versione per l'export

Nella pagina della build, alla domanda sulla crittografia non serve rispondere: il pacchetto dichiara già
`ITSAppUsesNonExemptEncryption = NO` (solo HTTPS di sistema).
