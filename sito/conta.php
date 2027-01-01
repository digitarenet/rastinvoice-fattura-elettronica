<?php
/*
 * Copyright (c) 2026 Andrea Re - info@digitare.net
 * Autore: Andrea Re @ 2026 - info@digitare.net
 *
 * Contatore anonimo delle visite e dei click del sito rastinvoice.it.
 *
 * js/sito.js invia qui, con navigator.sendBeacon, la pagina vista oppure il nome del pulsante cliccato.
 * Si salvano solo totali aggregati per mese: pagine viste, ingressi dall'esterno, sito di provenienza
 * (solo il nome del dominio) e click sui pulsanti. Nessun cookie, nessun dato salvato sul dispositivo,
 * nessun indirizzo IP né browser conservato: i totali non sono riconducibili a nessun visitatore.
 *
 * I dati stanno nella cartella "privato" accanto alla radice del sito (file statistiche-AAAA-MM.json),
 * se PHP può scriverci, altrimenti nella cartella temporanea del server. Si leggono da statistiche.php.
 */

declare(strict_types=1);

header('Cache-Control: no-store');
header('X-Robots-Tag: noindex');

// Si accettano solo invii POST dal sito stesso
if (($_SERVER['REQUEST_METHOD'] ?? '') !== 'POST') {
    http_response_code(405);
    exit;
}
$origine = (string)($_SERVER['HTTP_ORIGIN'] ?? '');
if ($origine !== '' && !preg_match('#^https?://(www\.)?rastinvoice\.it$|^http://(localhost|127\.0\.0\.1)(:\d+)?$#', $origine)) {
    http_response_code(403);
    exit;
}
http_response_code(204);

// Programmi automatici: non contati (il browser serve solo a questo controllo, non viene salvato)
$browser = (string)($_SERVER['HTTP_USER_AGENT'] ?? '');
if ($browser === '' || preg_match('/bot|crawl|spider|slurp|preview|headless|lighthouse|curl|wget|python|scrapy/i', $browser)) {
    exit;
}

$dati = dirname(__DIR__) . '/privato';
$cartella = is_dir($dati) && is_writable($dati) ? $dati : sys_get_temp_dir();

// Limiti al numero di voci diverse, così il file non cresce anche se qualcuno invia valori inventati
const MAX_PAGINE = 100;
const MAX_CLICK = 100;
const MAX_PROVENIENZE = 200;

$tipo = (string)($_POST['t'] ?? '');
$voce = (string)($_POST['v'] ?? '');
$provenienza = (string)($_POST['p'] ?? '');

if ($tipo === 'pagina') {
    // Solo pagine che esistono davvero nel sito
    if ($voce !== '/' && !(preg_match('#^/[a-z0-9-]{1,80}\.html$#', $voce) && is_file(__DIR__ . $voce))) {
        exit;
    }
    // Dominio di provenienza: solo nome, senza percorso; i motori di ricerca raggruppati per nome
    $dominio = '';
    if ($provenienza !== '') {
        $host = strtolower((string)parse_url($provenienza, PHP_URL_HOST));
        $host = (string)preg_replace('/^(www|m|l|lm)\./', '', $host);
        if ($host !== '' && !preg_match('/(^|\.)rastinvoice\.it$/', $host)) {
            $dominio = preg_match('/^[a-z0-9.-]{1,100}$/', $host) ? $host : 'altro';
            if (preg_match('/(^|\.)google\./', $dominio)) $dominio = 'google';
            elseif (preg_match('/(^|\.)bing\.com$/', $dominio)) $dominio = 'bing';
        }
    }
} elseif ($tipo === 'click') {
    if (!preg_match('/^[a-z0-9-]{1,40}$/', $voce)) {
        exit;
    }
} else {
    exit;
}

$mese = date('Y-m');
$giorno = date('Y-m-d');
$file = $cartella . '/statistiche-' . $mese . '.json';

$fp = @fopen($file, 'c+');
if ($fp === false || !flock($fp, LOCK_EX)) {
    exit;
}
$contenuto = stream_get_contents($fp);
$s = json_decode($contenuto !== false && $contenuto !== '' ? $contenuto : '{}', true);
if (!is_array($s)) {
    $s = [];
}
$s += ['pagine' => [], 'giorni' => [], 'ingressi' => 0, 'provenienze' => [], 'click' => []];

/** Aggiunge 1 alla voce, rispettando il numero massimo di voci diverse. */
function aggiungi(array &$elenco, string $chiave, int $massimo): void
{
    if (!isset($elenco[$chiave]) && count($elenco) >= $massimo) {
        $chiave = 'altro';
    }
    $elenco[$chiave] = ($elenco[$chiave] ?? 0) + 1;
}

if ($tipo === 'pagina') {
    aggiungi($s['pagine'], $voce, MAX_PAGINE);
    $s['giorni'][$giorno] = ($s['giorni'][$giorno] ?? 0) + 1;
    if ($provenienza === '' || $dominio !== '') {
        // Ingresso nel sito: arrivo da un altro sito o diretto (indirizzo digitato, segnalibro, app)
        $s['ingressi']++;
        aggiungi($s['provenienze'], $dominio !== '' ? $dominio : 'diretto', MAX_PROVENIENZE);
    }
} else {
    aggiungi($s['click'], $voce, MAX_CLICK);
}

ftruncate($fp, 0);
rewind($fp);
fwrite($fp, (string)json_encode($s, JSON_UNESCAPED_SLASHES | JSON_PRETTY_PRINT));
fflush($fp);
flock($fp, LOCK_UN);
fclose($fp);
