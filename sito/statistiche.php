<?php
/*
 * Copyright (c) 2026 Andrea Re - info@digitare.net
 * Autore: Andrea Re @ 2026 - info@digitare.net
 *
 * Pagina riservata con i totali raccolti da conta.php e i download delle release di GitHub.
 *
 * Accesso con utente e password (autenticazione HTTP, solo in HTTPS). La password non è nel codice:
 * in rastinvoice-config.php va la sua impronta, da creare con
 *   php -r 'echo password_hash("la-password", PASSWORD_DEFAULT), "\n";'
 * nella voce 'statistiche_password'. Senza impronta la pagina resta chiusa.
 */

declare(strict_types=1);

header('Cache-Control: no-store');
header('X-Robots-Tag: noindex, nofollow');

$config = ['statistiche_utente' => 'andrea', 'statistiche_password' => '', 'github_repo' => 'digitarenet/rastinvoice-fattura-elettronica'];
foreach ([dirname(__DIR__) . '/privato', dirname(__DIR__), __DIR__] as $c) {
    if (is_file($c . '/rastinvoice-config.php')) {
        $config = array_merge($config, (array)require $c . '/rastinvoice-config.php');
        break;
    }
}
$dati = dirname(__DIR__) . '/privato';
$cartella = is_dir($dati) && is_writable($dati) ? $dati : sys_get_temp_dir();

// Accesso
$impronta = (string)$config['statistiche_password'];
$utente = (string)($_SERVER['PHP_AUTH_USER'] ?? '');
$password = (string)($_SERVER['PHP_AUTH_PW'] ?? '');
// Con PHP-FPM (DirectAdmin) le credenziali arrivano solo nell'intestazione, passata da .htaccess
$intestazione = (string)($_SERVER['HTTP_AUTHORIZATION'] ?? $_SERVER['REDIRECT_HTTP_AUTHORIZATION'] ?? '');
if ($utente === '' && stripos($intestazione, 'Basic ') === 0) {
    [$utente, $password] = array_pad(explode(':', (string)base64_decode(substr($intestazione, 6)), 2), 2, '');
}
if ($impronta === '' || !hash_equals((string)$config['statistiche_utente'], $utente) || !password_verify($password, $impronta)) {
    if ($utente !== '') {
        sleep(2); // rallenta i tentativi ripetuti
    }
    header('WWW-Authenticate: Basic realm="Statistiche RastInvoice", charset="UTF-8"');
    http_response_code(401);
    echo $impronta === '' ? 'Pagina non configurata: manca statistiche_password in rastinvoice-config.php.' : 'Accesso riservato.';
    exit;
}

function h(string $t): string
{
    return htmlspecialchars($t, ENT_QUOTES, 'UTF-8');
}

/** Tabella con le voci ordinate dal valore più alto. */
function tabella(string $titolo, array $voci, string $colonna, array $nomi = []): string
{
    arsort($voci);
    $righe = '';
    foreach ($voci as $k => $n) {
        $righe .= '<tr><td>' . h($nomi[$k] ?? (string)$k) . '</td><td class="n">' . number_format((int)$n, 0, ',', '.') . '</td></tr>';
    }
    if ($righe === '') {
        $righe = '<tr><td colspan="2">Nessun dato</td></tr>';
    }
    return '<h2>' . h($titolo) . '</h2><table><thead><tr><th scope="col">' . h($colonna) . '</th><th scope="col" class="n">Totale</th></tr></thead><tbody>' . $righe . '</tbody></table>';
}

// Mesi disponibili
$mesi = [];
foreach (glob($cartella . '/statistiche-*.json') ?: [] as $f) {
    if (preg_match('/statistiche-(\d{4}-\d{2})\.json$/', $f, $m)) {
        $mesi[] = $m[1];
    }
}
rsort($mesi);
$mese = (string)($_GET['mese'] ?? ($mesi[0] ?? date('Y-m')));
if (!preg_match('/^\d{4}-\d{2}$/', $mese)) {
    $mese = date('Y-m');
}
$s = is_file($cartella . "/statistiche-$mese.json")
    ? (array)json_decode((string)file_get_contents($cartella . "/statistiche-$mese.json"), true) : [];
$s += ['pagine' => [], 'giorni' => [], 'ingressi' => 0, 'provenienze' => [], 'click' => []];
ksort($s['giorni']);

// Download dalle release di GitHub (contatore pubblico di GitHub), aggiornati al massimo ogni ora
function download_github(string $cartella, string $repo): array
{
    $cache = $cartella . '/statistiche-github.json';
    if (is_file($cache) && time() - filemtime($cache) < 3600) {
        return (array)json_decode((string)file_get_contents($cache), true);
    }
    $url = 'https://api.github.com/repos/' . $repo . '/releases?per_page=100';
    $intestazioni = "User-Agent: rastinvoice.it\r\nAccept: application/vnd.github+json\r\n";
    $risposta = @file_get_contents($url, false, stream_context_create(['http' => ['header' => $intestazioni, 'timeout' => 8]]));
    if ($risposta === false && function_exists('curl_init')) {
        $ch = curl_init($url);
        curl_setopt_array($ch, [CURLOPT_RETURNTRANSFER => true, CURLOPT_TIMEOUT => 8,
            CURLOPT_HTTPHEADER => ['User-Agent: rastinvoice.it', 'Accept: application/vnd.github+json']]);
        $risposta = curl_exec($ch);
        curl_close($ch);
    }
    $release = is_string($risposta) ? json_decode($risposta, true) : null;
    if (!is_array($release)) {
        return is_file($cache) ? (array)json_decode((string)file_get_contents($cache), true) : [];
    }
    $totali = [];
    foreach ($release as $r) {
        foreach ((array)($r['assets'] ?? []) as $a) {
            $nome = (string)($a['name'] ?? '');
            // Solo i pacchetti, non firme e latest.json dell'aggiornamento automatico
            if (preg_match('/\.(exe|deb|rpm|AppImage|dmg|pkg|zip|flatpak)$/', $nome)) {
                $totali[$nome] = ($totali[$nome] ?? 0) + (int)($a['download_count'] ?? 0);
            }
        }
    }
    @file_put_contents($cache, json_encode($totali));
    return $totali;
}
$github = download_github($cartella, (string)$config['github_repo']);

$pagineViste = array_sum($s['pagine']);
$nomiClick = [
    'windows-store' => 'Windows: Microsoft Store',
    'windows-exe' => 'Windows: file .exe',
    'linux-deb' => 'Linux: .deb',
    'linux-rpm' => 'Linux: .rpm',
    'linux-appimage' => 'Linux: AppImage',
    'linux-aur' => 'Linux: AUR',
    'github' => 'Codice sorgente su GitHub',
    'paypal' => 'Donazione PayPal',
    'catalogo' => 'Catalogo Developers Italia',
];
$massimo = max([1] + $s['giorni']);
?>
<!doctype html>
<html lang="it">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <meta name="robots" content="noindex, nofollow">
  <title>Statistiche - RastInvoice</title>
  <link rel="stylesheet" href="statistiche.css">
</head>
<body>
  <main>
    <h1>Statistiche di rastinvoice.it</h1>
    <form method="get">
      <label for="mese">Mese</label>
      <select id="mese" name="mese">
        <?php foreach ($mesi ?: [$mese] as $m): ?>
          <option value="<?= h($m) ?>"<?= $m === $mese ? ' selected' : '' ?>><?= h($m) ?></option>
        <?php endforeach; ?>
      </select>
      <button type="submit">Mostra</button>
    </form>

    <ul class="riquadri">
      <li><span class="valore"><?= number_format($pagineViste, 0, ',', '.') ?></span> pagine viste</li>
      <li><span class="valore"><?= number_format((int)$s['ingressi'], 0, ',', '.') ?></span> visite (ingressi nel sito)</li>
      <li><span class="valore"><?= number_format(array_sum($s['click']), 0, ',', '.') ?></span> click sui pulsanti</li>
    </ul>

    <h2>Pagine viste per giorno</h2>
    <table class="giorni">
      <thead><tr><th scope="col">Giorno</th><th scope="col" class="n">Pagine</th><th scope="col"><span class="visually-hidden">Grafico</span></th></tr></thead>
      <tbody>
        <?php foreach ($s['giorni'] as $g => $n): ?>
          <tr><td><?= h((string)$g) ?></td><td class="n"><?= (int)$n ?></td>
            <td><meter min="0" max="<?= $massimo ?>" value="<?= (int)$n ?>"></meter></td></tr>
        <?php endforeach; ?>
        <?php if (!$s['giorni']): ?><tr><td colspan="3">Nessun dato</td></tr><?php endif; ?>
      </tbody>
    </table>

    <?= tabella('Click sui pulsanti', $s['click'], 'Pulsante', $nomiClick) ?>
    <?= tabella('Pagine', $s['pagine'], 'Pagina') ?>
    <?= tabella('Provenienza delle visite', $s['provenienze'], 'Sito') ?>
    <?= tabella('Download dalle release di GitHub (da sempre)', $github, 'File') ?>

    <p class="nota">Nessun cookie e nessun dato personale: solo totali. Le pagine viste contano anche i
      ricaricamenti; le visite sono gli arrivi da altri siti o diretti. Non conta chi ha JavaScript
      disattivato. Le installazioni dal Microsoft Store sono in Partner Center, Approfondimenti.</p>
  </main>
</body>
</html>
