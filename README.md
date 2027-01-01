<p align="center">
  <img src="store/immagini/logo/logo-su-fondo.svg" alt="RastInvoice, visualizzatore di fatture elettroniche" width="460">
</p>

# RastInvoice: visualizzatore di fatture elettroniche XML e P7M (FatturaPA)

**Visualizzatore gratuito e open source per la fattura elettronica italiana.** Apre, legge, stampa e converte in
PDF le fatture elettroniche in formato **FatturaPA** (fattura PA e fattura tra privati B2B): file `.xml`,
`.xml.p7m` firmati, archivi `.zip` ed email PEC. Funziona su **Windows, macOS e Linux**, senza installazione e
senza connessione a Internet.

Oltre a mostrare una singola fattura, tiene in ordine l'archivio delle fatture **ricevute ed emesse**: ricerca a
testo libero, filtri per data e per contatto, rubrica di clienti e fornitori e statistiche su fatturato e IVA.

RastInvoice è presente nel [catalogo del software open source per la Pubblica Amministrazione](https://catalogo-software.developers.italia.it/software/3401e89b-74a5-4606-adc8-162b49cde124)
di Developers Italia.

> Copyright (c) 2026 Andrea Re - info@digitare.net - [digitare.net](https://www.digitare.net)
> Fino alla versione 0.9.0 il programma si chiamava RustinVoice; il repository si è chiamato prima `rust-in-voice`
> e poi `rastinvoice`. I vecchi indirizzi vengono reindirizzati automaticamente.

Apre fatture emesse e ricevute in tutti i formati in cui arrivano di solito: `.xml`, `.xml.p7m` firmati (anche in base64 o con più firme), lotti con più documenti, fatture semplificate. Riconosce ricevute e notifiche del Sistema di Interscambio senza confonderle con le fatture.

![Elenco dei documenti e vista Moderna di una fattura](docs/immagini/documenti.png)

## Scarica RastInvoice

<!-- Collegamento provvisorio da sostituire quando la scheda è pubblicata:
     Mac App Store: https://apps.apple.com/it/app/<id>. -->

<p align="center">
  <a href="https://apps.microsoft.com/detail/9P4DGT99P024?hl=it-IT&gl=IT"><img src="https://img.shields.io/badge/Microsoft%20Store-Scarica-0078D4?style=for-the-badge" alt="Scarica dal Microsoft Store"></a>
  &nbsp;
  <a href="https://apps.apple.com/it/"><img src="https://img.shields.io/badge/Mac%20App%20Store-Scarica-000000?style=for-the-badge&logo=apple&logoColor=white" alt="Scarica dal Mac App Store"></a>
</p>
<!-- Badge Flathub da ripristinare quando l'app è accettata su Flathub:
<p align="center">
  <a href="https://flathub.org/apps/net.digitare.rastinvoice"><img src="https://flathub.org/api/badge?locale=it" alt="Scarica da Flathub" height="56"></a>
</p>
-->
<p align="center">
  <a href="https://github.com/digitarenet/rastinvoice-fattura-elettronica/releases/latest/download/RastInvoice-windows-x64.exe"><img src="https://img.shields.io/badge/Windows-.exe-0078D4?style=for-the-badge&logo=windows&logoColor=white" alt="Eseguibile per Windows"></a>
  <a href="https://github.com/digitarenet/rastinvoice-fattura-elettronica/releases/latest/download/RastInvoice-linux-amd64.deb"><img src="https://img.shields.io/badge/Debian%20e%20Ubuntu-.deb-A81D33?style=for-the-badge&logo=debian&logoColor=white" alt="Pacchetto .deb per Debian e Ubuntu"></a>
  <a href="https://github.com/digitarenet/rastinvoice-fattura-elettronica/releases/latest/download/RastInvoice-linux-x86_64.rpm"><img src="https://img.shields.io/badge/Fedora%20e%20openSUSE-.rpm-294172?style=for-the-badge&logo=fedora&logoColor=white" alt="Pacchetto .rpm per Fedora e openSUSE"></a>
  <a href="https://github.com/digitarenet/rastinvoice-fattura-elettronica/releases/latest/download/RastInvoice-linux-x86_64.AppImage"><img src="https://img.shields.io/badge/Linux-AppImage-333333?style=for-the-badge&logo=linux&logoColor=white" alt="AppImage per Linux"></a>
  <a href="https://aur.archlinux.org/packages/rastinvoice-bin"><img src="https://img.shields.io/badge/Arch%20Linux-AUR-1793D1?style=for-the-badge&logo=archlinux&logoColor=white" alt="Pacchetto AUR per Arch Linux"></a>
</p>

| Sistema | Dove scaricarlo | Prezzo |
| --- | --- | --- |
| Windows 10 e 11 | [Microsoft Store](https://apps.microsoft.com/detail/9P4DGT99P024?hl=it-IT&gl=IT); in alternativa [file `.exe`](https://github.com/digitarenet/rastinvoice-fattura-elettronica/releases/latest/download/RastInvoice-windows-x64.exe) senza installazione | gratuito |
| macOS (Intel e Apple Silicon) | [Mac App Store](https://apps.apple.com/it/) | 2,99 € |
| Linux, tutte le distribuzioni | [AppImage](https://github.com/digitarenet/rastinvoice-fattura-elettronica/releases/latest/download/RastInvoice-linux-x86_64.AppImage) | gratuito |
| Debian, Ubuntu, Linux Mint | [pacchetto `.deb`](https://github.com/digitarenet/rastinvoice-fattura-elettronica/releases/latest/download/RastInvoice-linux-amd64.deb) | gratuito |
| Fedora, openSUSE, RHEL | [pacchetto `.rpm`](https://github.com/digitarenet/rastinvoice-fattura-elettronica/releases/latest/download/RastInvoice-linux-x86_64.rpm) | gratuito |
| Arch Linux, Manjaro | [pacchetto AUR `rastinvoice-bin`](https://aur.archlinux.org/packages/rastinvoice-bin), curato da Aldo Latino | gratuito |
| Qualsiasi sistema | [codice sorgente](#compilazione) | gratuito |

Tutte le versioni e le note di rilascio sono nelle [release di GitHub](https://github.com/digitarenet/rastinvoice-fattura-elettronica/releases).

**Windows: avviso al primo avvio del file `.exe`.** Il file `.exe` non ha una firma digitale, quindi Windows
mostra «Windows ha protetto il PC»: scegliere **Ulteriori informazioni** e poi **Esegui comunque**. La versione
del Microsoft Store è firmata, non mostra avvisi e si aggiorna da sola.


## Funzionalità

**Apertura dei documenti**
- Fatture ordinarie (FPR12), verso la Pubblica Amministrazione (FPA12) e semplificate (FSM10), secondo le
  specifiche FatturaPA 1.10.
- File `.xml` in UTF-8, UTF-16, ISO-8859-1 e Windows-1252.
- File firmati `.p7m` in formato DER, BER o base64, anche con più firme annidate.
- Lotti con più documenti nello stesso file.
- Archivi `.zip`, email PEC `.eml` e messaggi Outlook `.msg` letti al loro interno, senza estrarli.
- Cartelle intere con tutte le sottocartelle, anche su disco di rete o NAS, più file singoli e trascina e rilascia
  di file e cartelle.
- Indice locale per avvii rapidi anche con decine di migliaia di documenti.

**Consultazione**
- Separazione automatica fra **ricevute** ed **emesse** in base alla propria partita IVA, che l'applicazione
  propone da sola.
- Sezioni per tutti i documenti, ricevute, emesse, da leggere, contrassegnate, con anomalie e per anno.
- Ricerca a testo libero (numero, soggetto, partita IVA, descrizione, importo), filtri per date e per contatto,
  cinque ordinamenti.
- Elenco virtuale fluido anche con migliaia di righe, con stato letto e da leggere, contrassegni e scadenze.

**Viste della fattura**
- Vista **Moderna**, compatta e leggibile, con ingrandimento.
- Vista con il **foglio di stile ufficiale AssoSoftware**, scaricabile dalle impostazioni o importabile da file.
  La applica un motore XSLT nativo, che non dipende dal motore web di sistema.
- Vista **XML**, formattata o originale.
- **Controlli formali e di calcolo** con i codici di errore del Sistema di Interscambio: totali, IVA, partite IVA,
  codici fiscali, IBAN.
- **Verifica della firma**: integrità, firmatario, certificatore accreditato AgID e revoca del certificato.
- **Verifica delle PEC**: firma del gestore sulle email PEC da cui provengono le fatture.

**Allegati**
- Visualizzatore integrato per PDF, immagini, Word (`.docx`), Excel e ODS, CSV, testo, HTML e archivi zip,
  anche annidati.
- Apertura con il programma predefinito, in una cartella protetta e con l'avviso di sicurezza di Windows.
- Salvataggio su disco.

**Notifiche SdI**
- Ricevute e notifiche del Sistema di Interscambio (RC, NS, MC, NE, DT, AT, EC, SE) riconosciute e collegate
  alla fattura a cui si riferiscono.
- Stato di ogni fattura nell'anteprima, con la cronologia delle notifiche e la spiegazione di ogni sigla.

**Clienti, fornitori e statistiche**
- **Rubrica** clienti e fornitori con documenti, totali e IVA per anno.
- **Statistiche** per anno o per tutto il periodo: fatturato, acquisti, IVA a debito e a credito, scissione dei
  pagamenti, saldo IVA indicativo, grafico mensile o annuale, classifica di clienti e fornitori.

**Stampa ed esportazione**
- Stampa della fattura.
- PDF della fattura creato direttamente dal programma, senza finestra di stampa: si apre nel visualizzatore
  integrato, da cui si salva o si apre con il programma predefinito. Formato A4, testo selezionabile.
- Salvataggio in HTML e salvataggio dell'XML estratto dalla busta firmata.
- Esportazione dell'elenco in CSV, con protezione contro le formule nei fogli di calcolo.

**Riservatezza, portabilità e accessibilità**
- Funziona **senza installazione e senza connessione**: nessun dato lascia il computer e i file originali non
  vengono mai modificati.
- **Modalità portable**: i dati vengono salvati accanto al programma, per esempio su una chiavetta USB.
- Interfaccia secondo il **design system di Designers Italia**, progettata per le **WCAG 2.1 AA**, con ingrandimento
  fino al 200% (vedi [Accessibilità](#accessibilità)).
- Riga di comando per uso in script e integrazioni (vedi [Riga di comando](#riga-di-comando)).
- Controllo facoltativo delle nuove versioni, disattivato in modo predefinito. Oltre a questo, Internet serve
  solo per il download del foglio di stile e, se lo consenti alla prima verifica di una firma o di una PEC, per
  l'elenco dei certificatori AgID e le liste dei certificati revocati (nessun dato della fattura viene inviato).

**Distribuzione**
- **Windows:** [Microsoft Store](https://apps.microsoft.com/detail/9P4DGT99P024?hl=it-IT&gl=IT), gratuito: il pacchetto MSIX (`store/microsoft/msix.ps1`) viene
  firmato dallo Store, quindi Windows non mostra avvisi. In alternativa, file `.exe` senza installazione nelle
  release di GitHub (senza firma digitale: al primo avvio compare l'avviso di SmartScreen).
- **macOS:** Mac App Store, 2,99 €.
- **Linux:** `.deb` per Debian e Ubuntu, `.rpm` per Fedora e openSUSE e AppImage nelle
  [release di GitHub](https://github.com/digitarenet/rastinvoice-fattura-elettronica/releases).
- **Arch Linux:** pacchetto [`rastinvoice-bin`](https://aur.archlinux.org/packages/rastinvoice-bin) su AUR,
  preparato e mantenuto da Aldo Latino, che ringraziamo.
- Chi preferisce può compilare il programma dai sorgenti su qualsiasi sistema (vedi Compilazione).
- Materiale per gli store nella cartella [`store/`](store/README.md); i pacchetti si compilano in locale con gli
  script descritti lì.

## Sostieni il progetto

RastInvoice è gratuito. Se ti è utile puoi sostenerne lo sviluppo con una donazione su
[PayPal](https://www.paypal.biz/digitarenet). Chi lo desidera viene citato tra i sostenitori nei Credits del
programma: basta scriverlo a rastinvoice@digitare.net.

## Requisiti e supporto

| Sistema | Requisiti |
| --- | --- |
| Windows 11 | nessuno: WebView2 è già incluso |
| Windows 10 (64 bit) | componente Microsoft Edge WebView2, già presente se Windows è aggiornato |
| Windows 8.1, 8, 7 | non supportati: Microsoft non aggiorna più WebView2 su questi sistemi e gli strumenti di compilazione attuali producono programmi solo per Windows 10 e successivi |
| macOS | 10.13 High Sierra o successivo, Intel o Apple Silicon |
| Linux | distribuzioni recenti a 64 bit con WebKitGTK 4.1 (Ubuntu 22.04, Debian 12, Fedora 38 o successive) |

**WebView2 su Windows 10.** WebView2 è il componente di Microsoft che disegna l'interfaccia del programma ed è
già presente in Windows 10 aggiornato. Se RastInvoice non si avvia, scaricare e installare "Evergreen
Bootstrapper" dalla [pagina ufficiale di WebView2](https://developer.microsoft.com/microsoft-edge/webview2/),
poi riavviare il programma. Basta farlo una volta.

**Assistenza.** Per problemi o richieste: [segnalazioni su GitHub](https://github.com/digitarenet/rastinvoice-fattura-elettronica/issues)
oppure info@digitare.net, indicando versione di RastInvoice e di Windows.

## Immagini

Le immagini usano un archivio dimostrativo con dati di fantasia.

| | |
| --- | --- |
| ![Statistiche con grafico mensile, IVA e classifiche](docs/immagini/statistiche.png) | ![Rubrica clienti e fornitori con riepilogo per anno](docs/immagini/rubrica.png) |
| **Statistiche**: fatturato, IVA e classifiche | **Clienti e fornitori**: riepilogo per anno e documenti |
| ![Fattura con il foglio di stile AssoSoftware](docs/immagini/assosoftware.png) | ![Allegato PDF nel visualizzatore integrato](docs/immagini/allegato.png) |
| **Foglio di stile AssoSoftware** con motore XSLT nativo | **Allegati** nel visualizzatore integrato |
| ![Notifiche del Sistema di Interscambio collegate alle fatture](docs/immagini/notifiche.png) | ![Elenco dei documenti e vista Moderna](docs/immagini/documenti.png) |
| **Notifiche SdI** collegate alle fatture | **Documenti** e vista Moderna |

Versione attuale: **1.4.0** (vedi il [registro delle modifiche](docs/CHANGELOG.md)).

## Domande frequenti

**Come si apre una fattura elettronica XML?**
Si apre il file `.xml` con RastInvoice (doppio clic, trascina e rilascia o menu Apri): la fattura viene mostrata
in una vista leggibile al posto del codice XML. Si può aprire anche un'intera cartella di fatture.

**Come si apre un file `.xml.p7m`?**
Il file `.p7m` è la fattura elettronica con firma digitale. RastInvoice lo apre direttamente, senza programmi di
firma come Dike o ArubaSign, ne estrae l'XML e verifica integrità della firma e firmatario.

**Come si converte una fattura elettronica in PDF?**
Dall'anteprima della fattura si sceglie PDF: il file viene creato direttamente dal programma, in formato A4 con
testo selezionabile. Si può anche stampare o salvare in HTML.

**Serve una connessione a Internet o un account?**
No. Le fatture restano sul computer e non vengono inviate a nessun server. Internet serve solo, se lo si chiede,
per scaricare il foglio di stile ufficiale, controllare le nuove versioni o verificare certificatore e revoca
delle firme e delle PEC. Senza connessione questi controlli risultano "non verificabili".

**Si possono vedere le fatture scaricate dal cassetto fiscale o ricevute via PEC?**
Sì: si possono aprire i file scaricati dal portale Fatture e Corrispettivi dell'Agenzia delle Entrate, gli
archivi `.zip`, le email PEC `.eml` e i messaggi Outlook `.msg`, senza estrarli.

**Funziona anche con le fatture verso la Pubblica Amministrazione?**
Sì: fattura PA (FPA12), fattura tra privati (FPR12) e fattura semplificata (FSM10), secondo le specifiche
FatturaPA 1.10.

## Stato del progetto

Le funzioni disponibili sono descritte in [Funzionalità](#funzionalità), le novità di ogni versione nel
[registro delle modifiche](docs/CHANGELOG.md) e le prossime attività nella [roadmap](ROADMAP.md).

## Struttura

```
crates/
  rustinvoice-core/     nucleo: modello dati, lettura, buste firmate (nessuna dipendenza grafica)
  rustinvoice-render/   vista "Moderna" in HTML a partire dal modello dati
  rustinvoice-cli/      riga di comando (`rastinvoice`)
  rustinvoice-xslt/     motore XSLT 1.0 / XPath 1.0 per i fogli di stile
apps/
  desktop/              applicazione desktop (Tauri 2 + Svelte 5 + Bootstrap Italia)
    src/                interfaccia
    src-tauri/          parte nativa in Rust
sito/                   sito rastinvoice.it (HTML, CSS, JavaScript e modulo contatti in PHP)
store/                  testi, immagini e configurazioni per gli store
```

## Compilazione

Serve [Rust](https://www.rust-lang.org/tools/install) 1.98 o successivo (`rustup update` per aggiornarlo).

```sh
cargo build --release
cargo test
```

L'eseguibile si trova in `target/release/rastinvoice` (`rastinvoice.exe` su Windows).

### Applicazione desktop

Servono anche [Node.js](https://nodejs.org) 20.19, 22.12 o successivo (consigliato il 24) e i prerequisiti di Tauri per il proprio sistema
([elenco](https://v2.tauri.app/start/prerequisites/)): su Windows WebView2, già presente in Windows 10 e 11;
su Linux i pacchetti di sviluppo di WebKitGTK 4.1.

```sh
cargo run -p rustinvoice-desktop                    # avvio (anche dal pulsante Run dell'IDE)
cargo build --release -p rustinvoice-desktop        # eseguibile in target/release

cd apps/desktop
npm run app:dev     # sviluppo con ricarica automatica dell'interfaccia
npm run app:build   # eseguibile singolo in target/release
npx tauri build     # anche installer/pacchetti (NSIS, AppImage, DMG)
```

Con `cargo build` e `cargo run` l'interfaccia viene ricompilata automaticamente (con `npm`) quando i suoi
sorgenti sono più recenti dell'ultima compilazione. Per disattivare questo passaggio impostare la variabile
d'ambiente `RUSTINVOICE_SENZA_NPM=1`. In RustRover sono già pronte le configurazioni di avvio
"RastInvoice desktop", "Crea EXE" e "Test".

L'eseguibile `target/release/rustinvoice-desktop` non richiede installazione. Al primo avvio chiede dove
salvare i dati: nel profilo utente oppure accanto al programma (**modalità portable**, per esempio su una
chiavetta USB, con la cartella `dati` creata automaticamente). La scelta si può cambiare dalle Impostazioni.

Il foglio di stile ufficiale AssoSoftware non è incluso: si scarica dalle impostazioni dell'applicazione
(dal sito ufficiale) oppure si importa da un file `.xsl` o `.zip`. Il foglio viene applicato da un motore
XSLT 1.0 scritto apposta per RastInvoice (`crates/rustinvoice-xslt`), che non dipende dal supporto XSLT del
motore web di sistema; quest'ultimo resta solo come riserva. Il motore copre istruzioni e funzioni usate
dai fogli di stile per la FatturaPA, con limiti di ricorsione e di dimensione del risultato.

## Riga di comando

Il programma `rastinvoice` (`rastinvoice.exe` su Windows) si ottiene con `cargo build --release -p rustinvoice-cli`
e si trova in `target/release`. Legge gli stessi formati dell'applicazione desktop: `.xml`, `.p7m`, lotti, fatture
semplificate e notifiche SdI.

| Comando | Cosa fa |
| --- | --- |
| `rastinvoice info <FILE>` | Riepilogo leggibile: formato, busta firmata, cedente e cessionario, per ogni documento tipo, numero, data, righe, totale, prima scadenza e allegati. Per le notifiche SdI: tipo, file a cui si riferisce, identificativo SdI ed errori. |
| `rastinvoice json <FILE>` | Intero modello dati in JSON, utile per integrazioni e altri programmi. |
| `rastinvoice scansiona <CARTELLA>` | Legge la cartella e tutte le sottocartelle, anche dentro archivi `.zip` ed email `.eml` e `.msg`, e stampa un elenco CSV separato da `;`. Colonne: `file`, `tipo`, `cedente`, `piva_cedente`, `cessionario`, `piva_cessionario`, `tipo_documento`, `numero`, `data`, `totale`. |
| `rastinvoice help [COMANDO]` | Guida generale o di un comando. |
| `rastinvoice --version` | Versione del programma. |

Opzioni comuni: `-h`, `--help` (guida) e `-V`, `--version` (versione). In caso di errore il messaggio va sullo
standard error e il codice di uscita è `1`; altrimenti è `0`.

```sh
# riepilogo leggibile
rastinvoice info IT01234567890_0A1B2.xml.p7m

# intero contenuto in JSON, per esempio filtrato con jq
rastinvoice json IT01234567890_0A1B2.xml | jq '.contenuto'

# elenco CSV di tutti i documenti di una cartella e delle sottocartelle
rastinvoice scansiona ./Fatture > elenco.csv
```

Il motore XSLT ha anche un programma di esempio, che applica un foglio di stile a un file XML e stampa l'HTML:

```sh
cargo run -p rustinvoice-xslt --example trasforma -- foglio_di_stile.xsl fattura.xml > fattura.html
```

## Versioni

Le modifiche di ogni versione sono descritte nel [registro delle modifiche](docs/CHANGELOG.md), consultabile
anche dalla voce **Credits** dell'applicazione. Le prossime attività sono nella [roadmap](ROADMAP.md).

## Riferimenti normativi

Il software è scritto a partire dalla documentazione pubblica dell'Agenzia delle Entrate sulla [fatturazione elettronica](https://www.agenziaentrate.gov.it/portale/fatturazione-elettronica-e-dati-fatture-transfrontaliere-new): specifiche tecniche del formato FatturaPA (versione 1.10, in vigore dall'11 gennaio 2027) ed elenco dei controlli del Sistema di Interscambio.

## Librerie utilizzate

Si ringraziano gli autori delle librerie open source su cui si basa il progetto.

| Libreria | Autori | Licenza |
| --- | --- | --- |
| [roxmltree](https://github.com/RazrFalcon/roxmltree) | Yevhenii Reizner | MIT / Apache-2.0 |
| [encoding_rs](https://github.com/hsivonen/encoding_rs) | Henri Sivonen | (MIT / Apache-2.0) e BSD-3-Clause |
| [rust_decimal](https://github.com/paupino/rust-decimal) | Paul Mason e contributori | MIT |
| [chrono](https://github.com/chronotope/chrono) | Kang Seonghoon, Brandon W Maister e contributori | MIT / Apache-2.0 |
| [serde](https://serde.rs), [serde_json](https://github.com/serde-rs/json) | Erick Tryzelaar, David Tolnay | MIT / Apache-2.0 |
| [thiserror](https://github.com/dtolnay/thiserror) | David Tolnay | MIT / Apache-2.0 |
| [base64](https://github.com/marshallpierce/rust-base64) | Marshall Pierce, Alice Maz | MIT / Apache-2.0 |
| [clap](https://github.com/clap-rs/clap) | Kevin K., Ed Page e contributori | MIT / Apache-2.0 |
| [walkdir](https://github.com/BurntSushi/walkdir) | Andrew Gallant | MIT / Unlicense |
| [Tauri](https://tauri.app) e plugin dialog, opener | Tauri Programme within The Commons Conservancy | MIT / Apache-2.0 |
| [rayon](https://github.com/rayon-rs/rayon) | Niko Matsakis, Josh Stone | MIT / Apache-2.0 |
| [ureq](https://github.com/algesten/ureq) | Martin Algesten | MIT / Apache-2.0 |
| [printpdf](https://github.com/fschutt/printpdf) | Felix Schütt | MIT |
| [ttf-parser](https://github.com/harfbuzz/ttf-parser) | Yevhenii Reizner | MIT / Apache-2.0 |
| [fatturapa](https://github.com/LucaCappelletti94/fatturapa) | Luca Cappelletti | MIT |
| [postacert](https://github.com/LucaCappelletti94/postacert) | Luca Cappelletti | MIT |
| [x509-cert, der](https://github.com/RustCrypto/formats) | RustCrypto Developers | MIT / Apache-2.0 |
| [jiff](https://github.com/BurntSushi/jiff) | Andrew Gallant | MIT / Unlicense |
| [zip](https://github.com/zip-rs/zip2) | Mathijs van de Nes, Marli Frost, Ryan Levick, Chris Hennick | MIT |
| [cfb](https://github.com/mdsteele/rust-cfb) | Matthew D. Steele | MIT |
| [rsa](https://github.com/RustCrypto/RSA), [sha1, sha2](https://github.com/RustCrypto/hashes), [p256, p384](https://github.com/RustCrypto/elliptic-curves) | RustCrypto Developers | MIT / Apache-2.0 |
| [calamine](https://github.com/tafia/calamine) | Johann Tuffe e contributori | MIT |
| [PDF.js](https://mozilla.github.io/pdf.js/) | Mozilla e contributori | Apache-2.0 |
| [mammoth](https://github.com/mwilliamson/mammoth.js) | Michael Williamson | BSD-2-Clause |
| [Svelte](https://svelte.dev) | Rich Harris e contributori | MIT |
| [Vite](https://vite.dev) | Evan You e contributori | MIT |
| [TypeScript](https://www.typescriptlang.org) | Microsoft | Apache-2.0 |
| [Bootstrap Italia](https://italia.github.io/bootstrap-italia/) | Designers Italia / Dipartimento per la trasformazione digitale | BSD-3-Clause |
| [Titillium Web](https://fonts.google.com/specimen/Titillium+Web) | Accademia di Belle Arti di Urbino | SIL Open Font License 1.1 |
| [Roboto Mono](https://fonts.google.com/specimen/Roboto+Mono) | Christian Robertson | Apache-2.0 |

L'interfaccia è realizzata con [Bootstrap Italia](https://italia.github.io/bootstrap-italia/), il kit ufficiale
del [design system di Designers Italia](https://designers.italia.it/design-system/), e ne segue le linee guida:
tipografia Titillium Web, palette e icone ufficiali, componenti (pulsanti, campi, selettori, schede, avvisi).
Gli elementi propri di un'applicazione desktop (elenco documenti, anteprima, grafici) sono costruiti con gli
stessi colori, caratteri e spaziature.

La verifica delle firme fino ai certificatori accreditati AgID usa la libreria
[fatturapa](https://github.com/LucaCappelletti94/fatturapa) e quella delle PEC la libreria
[postacert](https://github.com/LucaCappelletti94/postacert), entrambe di Luca Cappelletti (Copyright (c) 2026
Luca Cappelletti, licenza MIT); il controllo della revoca delle firme ne segue l'impostazione. Grazie a Luca
per averle segnalate.

L'elenco completo delle dipendenze, incluse quelle indirette, si ottiene con `cargo tree` e `npm ls`.

## Accessibilità

RastInvoice è progettato per i requisiti **WCAG 2.1 livello AA**, richiamati dalla norma EN 301 549 e dalle
Linee guida AgID (Legge Stanca):
- uso completo da tastiera, con fuoco sempre visibile e collegamento "Vai al contenuto principale";
- contrasti verificati;
- nomi accessibili e messaggi di stato annunciati;
- finestre modali che trattengono il fuoco;
- interfaccia ingrandibile fino al 200% con disposizione adattiva.

Lo strumento axe-core non rileva alcuna violazione su tutte le schermate. Restano da fare le prove con i
lettori di schermo NVDA e VoiceOver. Stato, verifiche e limiti sono descritti in [ACCESSIBILITA.md](docs/ACCESSIBILITA.md).

## Segnalazioni di sicurezza

Vedere [SECURITY.md](.github/SECURITY.md).

## Licenza

RastInvoice è software libero, distribuito con la licenza pubblica dell'Unione europea
[EUPL-1.2](LICENSE). La licenza ha lo stesso valore legale in tutte le lingue ufficiali dell'Unione: il
testo in italiano è allegato alla
[decisione di esecuzione (UE) 2017/863](https://eur-lex.europa.eu/eli/dec_impl/2017/863/oj) della Commissione europea.

In breve: il programma si può usare per qualunque scopo, anche commerciale, studiare, modificare e
ridistribuire. Chi distribuisce una versione modificata, o la mette a disposizione in rete, deve
pubblicarne il codice sorgente con la stessa licenza (o con una licenza compatibile indicata dalla
EUPL). Il programma è fornito senza garanzie.

Copyright (c) 2026 Andrea Re - info@digitare.net

## Autore

Andrea Re - [digitare.net](https://www.digitare.net) - info@digitare.net
