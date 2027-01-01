<!-- Copyright (c) 2026 Andrea Re - info@digitare.net - Autore: Andrea Re @ 2026 - info@digitare.net -->

# Sito rastinvoice.it

Sito di presentazione di RastInvoice, in HTML, CSS e JavaScript senza strumenti di compilazione. Il modulo
contatti usa un piccolo script PHP.

## Contenuto

| File | Cosa contiene |
| --- | --- |
| `index.html` | pagina principale: presentazione, open source, Designers Italia, funzionalità, scheda tecnica, immagini, download, domande frequenti, contatti |
| `come-aprire-fattura-elettronica-xml.html`, `come-aprire-file-p7m.html`, `fattura-elettronica-in-pdf.html` | guide per le ricerche più frequenti, con dati strutturati HowTo e FAQ |
| `404.html` | pagina non trovata |
| `llms.txt` | riassunto del prodotto per gli assistenti di ricerca |
| `manifest.webmanifest` | nome e icone per browser e dispositivi |
| `privacy.html` | informativa sulla privacy del sito e del modulo contatti |
| `grazie.html` | conferma dopo l'invio del modulo quando JavaScript è disattivato |
| `contatti.php` | invio del modulo per email, con `mail()` di PHP o SMTP autenticato |
| `conta.php` | contatore anonimo di pagine viste, visite, provenienza e click sui pulsanti, senza cookie |
| `statistiche.php`, `statistiche.css` | pagina riservata, con password, che mostra i totali del contatore e i download delle release di GitHub |
| `config-esempio.php` | modello della configurazione SMTP, da copiare come `rastinvoice-config.php` fuori dalla radice del sito |
| `prepara.sh`, `prepara.ps1` | (bash o PowerShell, stesso risultato) preparano in `target/sito/` le cartelle `public_html/` e `privato/` da caricare sul server |
| `.htaccess` | per Apache: HTTPS e dominio unico www, compressione, cache, intestazioni di sicurezza, pagina 404, blocco dei file di configurazione |
| `css/bootstrap-italia.min.css` | [Bootstrap Italia](https://italia.github.io/bootstrap-italia/) 2.18.0 (BSD-3-Clause), ridotto alle sole regole usate (24 KB invece di 600 KB) |
| `css/sito.css` | stili propri del sito; `prepara.sh` incorpora entrambi i fogli in ogni pagina e ne mette l'impronta SHA-256 nella Content-Security-Policy |
| `js/sito.js` | menu su schermi piccoli, contatore, galleria, invio del modulo |
| `fonts/` | Titillium Web (SIL Open Font License), ospitato localmente |
| `img/` | logo, icone, schermate in WebP, anteprima per i social, icone di Bootstrap Italia (`sprites.svg`) |
| `robots.txt`, `sitemap.xml` | indicazioni per i motori di ricerca |

Il sito non usa cookie, non salva nulla sul dispositivo e non carica nulla da altri server, quindi non serve il
banner dei cookie. Le statistiche di visita sono anonime e tenute sul server del sito (vedi sotto).

## Pubblicazione

Serve un hosting con PHP 8.1 o successivo. Su un VPS basta un server web con PHP-FPM.

1. Eseguire `sito/prepara.sh` (su Windows anche `pwsh sito/prepara.ps1`): crea in `target/sito/` la cartella `public_html/`, da copiare nella radice
   del dominio (`domains/rastinvoice.it/public_html/`), e la cartella `privato/` con la configurazione del
   modulo, da copiare accanto (`domains/rastinvoice.it/privato/`). Non usare `private_html` per i file
   riservati: sui server DirectAdmin è la radice del sito in HTTPS, quindi raggiungibile dal web.
2. Creare la casella `sito@rastinvoice.it`, che fa da mittente dei messaggi del modulo. I messaggi arrivano
   a `info@digitare.net`, con l'indirizzo di chi scrive come "Rispondi a".
3. Scegliere come inviare (vedi sotto) e mandare un messaggio di prova dal modulo.
4. Configurare SPF e DKIM del dominio `rastinvoice.it` per il server di invio, altrimenti i messaggi possono
   finire nello spam.
5. Attivare HTTPS e il reindirizzamento da `rastinvoice.it` a `www.rastinvoice.it` (o il contrario,
   aggiornando allora gli indirizzi in `index.html`, `privacy.html`, `robots.txt` e `sitemap.xml`).
6. Registrare il sito in Google Search Console e Bing Webmaster Tools e indicare `sitemap.xml`.

### Invio dei messaggi

**Senza credenziali (predefinito).** `contatti.php` usa la funzione `mail()` di PHP, cioè il server di posta
dell'hosting. Va bene sugli hosting condivisi che la offrono: non serve configurare nulla, se non mittente
e destinatario diversi da quelli predefiniti.

**Con SMTP autenticato (consigliato se `mail()` non c'è o i messaggi finiscono nello spam).** Copiare
`config-esempio.php` con il nome `rastinvoice-config.php` (in locale `sito/rastinvoice-config.php`, escluso
da git: `prepara.sh` lo mette in `privato/`) e caricarlo nella cartella `privato` accanto alla radice del
sito (`domains/rastinvoice.it/privato/`) o direttamente sopra la radice e indicare server, porta, utente e password della casella
`sito@rastinvoice.it`. In quella posizione il file con la password non è raggiungibile dal web e non finisce
nel repository. Se l'hosting non permette di scrivere sopra la radice, il file si può mettere accanto a
`contatti.php`: il file `.htaccess` ne blocca l'accesso sui server Apache.

### Protezione dallo spam

Il modulo non usa captcha (niente reCAPTCHA: cookie, dati a Google e consenso GDPR), per non chiedere nulla
ai visitatori e non caricare servizi esterni. I controlli, tutti in `contatti.php`:

- **gettone firmato**: all'apertura la pagina chiede a `contatti.php?gettone=1` un gettone con l'ora firmata
  (HMAC) e lo rimanda con il modulo. I programmi che inviano direttamente al modulo non ce l'hanno, e il tempo
  minimo di compilazione (3 secondi) non si può falsificare;
- **campo trappola** nascosto, che solo i programmi compilano;
- **limiti**: 5 invii all'ora per indirizzo IP, 5 messaggi in 5 minuti in tutto da qualsiasi IP (contro i
  programmi che cambiano indirizzo), 50 messaggi al giorno in tutto, 10 al giorno senza gettone
  (browser senza JavaScript, che restano supportati);
- **conferma di ricezione** solo con gettone e al massimo una al giorno per indirizzo email, così il modulo
  non può essere usato per mandare email a terzi;
- **più di 3 link** nel messaggio: scartato come spam;
- **avviso al gestore**: quando scatta il limite dei 5 minuti o quello giornaliero arriva un'email a
  `info@digitare.net` (o all'indirizzo `notifiche` della configurazione) con limite, conteggio, ora, IP e
  browser della richiesta bloccata. Al massimo un avviso per periodo, per non intasare la casella.

Ai programmi automatici il modulo risponde sempre "inviato". I registri (impronte cifrate di IP ed email,
con l'orario) e la chiave dei gettoni `rastinvoice-segreto` stanno nella cartella `privato/` se PHP può
scriverci, altrimenti nella cartella temporanea del server. I limiti si cambiano in `rastinvoice-config.php`. Se in futuro arrivasse
spam, si può aggiungere un captcha senza tracciamento come ALTCHA (ospitato sul sito) o Cloudflare
Turnstile, aggiornando l'informativa sulla privacy.

Se l'hosting non ha PHP, il modulo può puntare a un servizio esterno (per esempio Formspree): basta cambiare
l'attributo `action` del modulo in `index.html` e aggiornare l'informativa sulla privacy.

### Statistiche di visita

Niente Google Analytics: `js/sito.js` invia a `conta.php`, con `navigator.sendBeacon`, la pagina vista (con il
solo dominio di provenienza) e il nome dei pulsanti con attributo `data-conta` cliccati. `conta.php` aggiorna
un file JSON al mese (`privato/statistiche-AAAA-MM.json`) con soli totali: pagine viste per pagina e per giorno,
visite (arrivi da altri siti o diretti), provenienze e click. Non salva IP, browser né identificativi e non usa
cookie né archivi del browser, quindi non serve il consenso; i programmi automatici noti non vengono contati.
Le pagine viste includono i ricaricamenti e non si contano i visitatori unici, che richiederebbero un
identificativo.

Per leggere i totali:

1. creare l'impronta della password con `php -r 'echo password_hash("la-password", PASSWORD_DEFAULT), "\n";'`;
2. metterla in `rastinvoice-config.php` nella voce `statistiche_password` (utente predefinito `andrea`, voce
   `statistiche_utente`) e caricare il file in `privato/`;
3. aprire `https://www.rastinvoice.it/statistiche.php`.

La pagina mostra anche i download di ogni file delle release di GitHub (contatore pubblico di GitHub, letto
al massimo una volta all'ora). Le installazioni dal Microsoft Store sono in Partner Center. Per aggiungere un
pulsante al conteggio basta l'attributo `data-conta="nome"` (lettere minuscole, cifre e trattini); il nome
leggibile si aggiunge a `$nomiClick` in `statistiche.php`.

Prova in locale:

```sh
cd sito
php -S localhost:8000      # con PHP: anche il modulo risponde (senza inviare email reali, se manca sendmail)
python3 -m http.server     # senza PHP: tutto tranne il modulo
```

## Collegamenti da aggiornare

Il Microsoft Store è pubblicato (pulsante principale per Windows, con il file .exe come alternativa). Finché
la scheda del Mac App Store non è pubblicata, il suo pulsante è un segnaposto "Prossimamente"
(`<span>` con classe `presto`, sezione Scarica e piè di pagina di `index.html`): alla pubblicazione si
sostituisce con il collegamento definitivo qui sotto (la versione con i link si trova nella cronologia di git,
prima del commit "Sito: pulsanti Prossimamente"). I link a GitHub (sezione Open source, contatti, piè di
pagina, guide, informativa, `llms.txt`, dati strutturati) sono attivi.

I pulsanti per Windows (.exe) e Linux (.deb, .rpm, AppImage) scaricano direttamente il file dall'ultima release
pubblicata, con indirizzi che non cambiano a ogni versione:
`https://github.com/digitarenet/rastinvoice-fattura-elettronica/releases/latest/download/<nome>`, con `<nome>`
uguale a `RastInvoice-windows-x64.exe`, `RastInvoice-linux-amd64.deb`, `RastInvoice-linux-x86_64.rpm` o
`RastInvoice-linux-x86_64.AppImage`. Ogni release deve contenere tutti e quattro i file (vedi
`store/README.md`, "Rilascio su GitHub"). L'exe resta come alternativa al Microsoft Store: se un giorno si
toglie, vanno tolti anche il pulsante, la nota `#avviso-windows` e il link nel piè di pagina.

| Destinazione | Collegamento provvisorio | Collegamento definitivo |
| --- | --- | --- |
| Microsoft Store | — | `https://apps.microsoft.com/detail/9P4DGT99P024?hl=it-IT&gl=IT` (ID prodotto `9P4DGT99P024`), già definitivo |
| Mac App Store | `https://apps.apple.com/it/` | `https://apps.apple.com/it/app/rastinvoice/id<numero>` |
| Flathub | `https://flathub.org/apps/net.digitare.rastinvoice` | già definitivo |
| Windows (.exe) e pacchetti Linux | `releases/latest/download/<nome>` | già definitivo |

**Installazioni per campagna.** Aprendo il sito con `?cid=<campagna>` (per esempio
`https://www.rastinvoice.it/?cid=ads-novembre#scarica`), `js/sito.js` aggiunge lo stesso `cid` ai link con
`data-store="microsoft"`; Partner Center mostra poi le installazioni per campagna in **Approfondimenti →
Acquisizioni**. Per il Mac App Store servirà lo stesso meccanismo con i parametri `pt` e `ct`.

Per i pulsanti degli store il sito usa icone e testi propri. Se si preferiscono i badge ufficiali
(Microsoft, Apple, Flathub), vanno scaricati dalle pagine dei rispettivi programmi per sviluppatori e
salvati in `img/`, senza collegarli dai server esterni, così il sito continua a non inviare dati ad altri.

## Aggiornamenti

- **Nuova versione del programma:** aggiornare `softwareVersion` nei dati strutturati in `index.html`.
- **Nuove schermate:** sostituire i file in `docs/immagini/` e rigenerare le versioni WebP (1600, 800 e 400 pixel
  di larghezza) in `img/`.
- **Bootstrap Italia:** copiare `dist/svg/sprites.svg` dal pacchetto npm e ridurre il foglio di stile alle
  regole usate: `npx purgecss --css bootstrap-italia.min.css --content 'sito/*.html' sito/js/sito.js --font-face --keyframes --safelist aperto show active alert alert-success alert-danger alert-info alert-warning visually-hidden --output sito/css/`
  (`--font-face` toglie il carattere delle icone del lettore video, incorporato come `data:` e bloccato dalla CSP).
  Se si aggiungono pagine o classi nuove, ripetere la riduzione.
- **Nuove guide:** aggiungerle a `sitemap.xml`, a `llms.txt` e all'elenco Guide della pagina principale.

## SEO e motori di risposta AI

- Titolo, descrizione e H1 con le parole chiave principali (visualizzatore, fattura elettronica, XML, P7M, PDF).
- Dati strutturati schema.org: SoftwareApplication, FAQPage, WebSite e Person nella pagina principale; HowTo,
  FAQPage, BreadcrumbList e Article nelle guide. Si controllano con il
  [Test dei risultati multimediali](https://search.google.com/test/rich-results).
- Scheda tecnica con dati precisi (versione, prezzo, formati, licenza) e `llms.txt`: sono le parti che gli
  assistenti AI citano più volentieri.
- `robots.txt` ammette esplicitamente i crawler dei motori di ricerca e degli assistenti AI.
- Prestazioni: Lighthouse 96-99 in locale; sul server `.htaccess` aggiunge compressione e cache.
- Su Nginx servono le stesse regole di `.htaccess`: redirect a `https://www.`, gzip, `expires`, intestazioni,
  `error_page 404 /404.html` e il blocco di `rastinvoice-config.php`.
