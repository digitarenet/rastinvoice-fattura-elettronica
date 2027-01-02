# Registro delle modifiche

Novità, miglioramenti e correzioni di RastInvoice (fino alla 0.9.0 chiamato RustinVoice).

## 1.5.0 - 2027-01-01

### Aggiunto
- Specifiche FatturaPA 1.10, con il nuovo regime fiscale RF21.
- Fatture allegate ai messaggi Outlook .msg, comprese le PEC.
- PDF della fattura anche con lo stile AssoSoftware.
- Verifica del certificatore accreditato AgID e della revoca delle firme.
- Verifica della firma del gestore sulle email PEC.
- Avviso delle nuove versioni con l'elenco delle novità, solo con il consenso.
- Statistiche: IVA per mese e per trimestre.
- Statistiche: riepilogo per aliquota e natura.
- Statistiche: ritenute e netto da incassare.
- Statistiche: imposta di bollo per trimestre con le scadenze.
- Statistiche: soglia del forfettario del Terzo settore (RF21).

### Modificato
- Pulsanti Stampa e PDF con etichetta e stile indicato.
- Statistiche: soglie del forfettario della legge di bilancio 2027.
- Clienti e fornitori: vendite e acquisti separati, totali IVA inclusa.
- Su macOS i suggerimenti dei pulsanti indicano le scorciatoie con ⌘ e ⌥.
- Su macOS serve la versione 11 Big Sur o successiva.

### Corretto
- Ctrl+P stampa la fattura mostrata.
- Statistiche: esclusi i documenti doppi, in valuta estera e le comunicazioni TD29.
- Statistiche: IVA in inversione contabile a debito e a credito.
- Statistiche: autofatture, scissione dei pagamenti e note di credito con importi negativi.
- Separatore delle migliaia in tutti gli importi.
- Clienti e fornitori: note di credito in negativo, esclusi documenti doppi, in valuta estera e TD29.
- Su macOS il pulsante Stampa non faceva nulla.

## 1.4.0

### Aggiunto
- Filtro per cliente nelle emesse e per fornitore nelle ricevute.
- Versione per Windows sul Microsoft Store.

### Corretto
- Sezione e anno scelti restano evidenziati insieme nel menu laterale.

## 1.3.0

### Aggiunto
- Versione per Windows scaricabile come file `.exe`, senza installazione.

### Modificato
- Il pulsante Scarica delle Impostazioni apre la pagina di download del sito.

## 1.2.2

### Corretto
- Elenco vuoto scegliendo un anno dopo Contrassegnate, Da leggere o Con anomalie.
- Alcune fatture vuote con il foglio di stile AssoSoftware.

## 1.2.1

### Modificato
- Nuovo logo e nuova icona del programma.

## 1.2.0

### Aggiunto
- Versione per il Mac App Store.

### Modificato
- Nuovo identificativo `net.digitare.rastinvoice`, con spostamento automatico dei dati.

## 1.1.6

### Modificato
- Menu di macOS in italiano.

## 1.1.5

### Modificato
- Logo di RastInvoice nella barra in alto.

## 1.1.0

### Aggiunto
- Aggiornamento dall'applicazione per le versioni Linux (AppImage, .deb e .rpm).

## 1.0.0

Prima versione stabile.

### Aggiunto
- Creazione diretta del PDF della fattura.

## 0.13.0

### Aggiunto
- Statistiche con vendite e acquisti con e senza IVA e ultimi 12 mesi.
- Riconoscimento del regime forfettario, con soglia dei ricavi.
- Sezione Sostieni RastInvoice nei Credits.

### Modificato
- Nelle versioni degli store gli aggiornamenti li gestisce lo store.

## 0.12.0

### Aggiunto
- Pulsanti Indietro e Avanti.

## 0.11.2

### Migliorato
- Righe delle Statistiche più leggibili e cliccabili.
- Installazione automatica di WebView2 su Windows.

## 0.11.0

### Aggiunto
- Pacchetti `.deb` e `.rpm` per Linux.
- Informativa sulla privacy.

## 0.10.3

### Corretto
- Nome errato dei file copiati nell'archivio con lo stesso nome di uno esistente.

### Modificato
- Finestra dei file trascinati più chiara.

## 0.10.2

### Corretto
- Casella "Ricorda la scelta" con due quadrati.
- Pulsanti dell'anteprima nascosti quando lo spazio non basta.

## 0.10.0

### Modificato
- Nuovo nome: RastInvoice.
- Comando della riga di comando rinominato in `rastinvoice`.

## 0.9.0

### Aggiunto
- Licenza open source EUPL-1.2.
- Pulsante Salva in PDF.
- Controllo facoltativo delle nuove versioni.
- Versione portatile per Windows.

### Sicurezza
- Lettura degli archivi ZIP aggiornata.

## 0.8.0

### Aggiunto
- Accessibilità secondo le WCAG 2.1 livello AA.
- Dimensione dell'interfaccia regolabile (100-200%).
- Pulsante Segna come da leggere.
- Sezione Accessibilità nei Credits.

### Modificato
- Contrasti migliorati.

### Rimosso
- Tema scuro.

## 0.7.0

### Migliorato
- Motore interno per la vista AssoSoftware.

## 0.6.1

### Modificato
- Interfaccia allineata al design system di Designers Italia.

## 0.6.0

### Aggiunto
- Sezione Statistiche.
- Totali per anno nella scheda di clienti e fornitori.

### Modificato
- Menu riorganizzato.

### Corretto
- Icona mancante in Clienti e fornitori.

## 0.5.0

### Aggiunto
- Scelta della cartella dati, anche portable.

## 0.4.1

### Modificato
- Notifiche SdI più chiare, collegate alle fatture.
- Stato SdI nell'anteprima della fattura.
- File non riconosciuti elencati a parte.

## 0.4.0

### Aggiunto
- Visualizzatore degli allegati integrato (PDF, immagini, Word, Excel, CSV, ZIP, P7M).

### Modificato
- Pagine Credits e Impostazioni più ampie.

## 0.3.2

### Sicurezza
- Protezioni su salvataggio dei file, collegamenti esterni, allegati ed esportazione CSV.

## 0.3.1

### Migliorato
- Avvio più rapido e lettura più veloce di cartelle di rete e NAS.

## 0.3.0

### Aggiunto
- Apertura di archivi .zip ed email .eml e PEC.
- Verifica della firma dei file .p7m.
- Controlli di validità con i codici errore dello SdI.
- Indice locale dei documenti.
- Avviso per le cartelle non raggiungibili.
- XML formattato.
- Zoom delle viste.
- Pagina Credits.

### Corretto
- Barra nera sulle voci selezionate in Windows.
- Documento precedente mostrato durante lo scorrimento.
- Apertura di allegati e cartelle bloccata.

## 0.2.0

### Aggiunto
- Applicazione desktop con elenco, ricerca, filtri, anteprima, rubrica, stampa ed esportazione.

## 0.1.0

### Aggiunto
- Lettura delle fatture FatturaPA 1.9.1 e delle notifiche SdI.
- Riga di comando.
