<!--
  Copyright (c) 2026 Andrea Re - info@digitare.net
  Autore: Andrea Re @ 2026 - info@digitare.net

  Rubrica di clienti e fornitori ricavata dai documenti in archivio. Vendite
  e acquisti sono separati e seguono le regole delle statistiche: note di
  credito in negativo, doppioni, altre valute e TD29 esclusi dai totali.
-->
<script lang="ts">
  import type { Voce } from "../lib/api";
  import {
    aggiungiImporti,
    importiVuoti,
    importoConSegno,
    rubrica,
    type Contatto,
    type Importi,
  } from "../lib/archivio";
  import { esclusioni, type MotivoEsclusione } from "../lib/conteggi";
  import { data, importo, iniziali } from "../lib/formato";
  import Icona from "./Icona.svelte";

  let {
    voci,
    propri,
    onApriDocumenti,
    onApriDocumento,
  }: {
    voci: Voce[];
    propri: Set<string>;
    onApriDocumenti: (chiave: string) => void;
    onApriDocumento: (v: Voce) => void;
  } = $props();

  let ruolo = $state<"tutti" | "cliente" | "fornitore">("tutti");
  let ricerca = $state("");
  let dal = $state("");
  let al = $state("");
  let ordine = $state<"nome" | "totale" | "recenti">("nome");
  let selezionato = $state<string | null>(null);

  const contatti = $derived.by(() => {
    const t = ricerca.toLowerCase().trim();
    const elenco = rubrica(voci, propri, dal, al).filter(
      (c) =>
        (ruolo === "tutti" || c.ruoli.has(ruolo)) &&
        (!t || c.nome.toLowerCase().includes(t) || c.chiave.toLowerCase().includes(t) || c.comune.toLowerCase().includes(t)),
    );
    const cmp: Record<typeof ordine, (a: Contatto, b: Contatto) => number> = {
      nome: (a, b) => a.nome.localeCompare(b.nome, "it", { sensitivity: "base" }),
      totale: (a, b) => b.vendite.totale + b.acquisti.totale - (a.vendite.totale + a.acquisti.totale),
      recenti: (a, b) => b.ultimo.localeCompare(a.ultimo),
    };
    return elenco.sort(cmp[ordine]);
  });

  const corrente = $derived(contatti.find((c) => c.chiave === selezionato) ?? null);

  const documenti = $derived(
    corrente
      ? voci
          .filter(
            (v) =>
              (v.cedente.chiave === corrente.chiave || v.cessionario.chiave === corrente.chiave) &&
              (!dal || v.data >= dal) &&
              (!al || v.data <= al),
          )
          .sort((a, b) => b.data.localeCompare(a.data))
      : [],
  );

  // Motivi di esclusione dai totali, calcolati su tutto l'archivio come nelle statistiche.
  const esclusi = $derived(esclusioni(voci));
  const MOTIVI: Record<MotivoEsclusione, string> = {
    duplicato: "documento presente più volte",
    valuta: "valuta diversa dall'euro",
    comunicazione: "comunicazione TD29",
  };

  // Totali per anno del contatto selezionato, separati tra vendite e acquisti.
  const perAnno = $derived.by(() => {
    const m = new Map<string, { anno: number; ruolo: "Vendite" | "Acquisti"; r: Importi }>();
    if (!corrente) return [];
    for (const v of documenti) {
      const ruolo = v.cessionario.chiave === corrente.chiave ? "Vendite" : "Acquisti";
      const chiave = `${v.anno}|${ruolo}`;
      const riga = m.get(chiave) ?? { anno: v.anno, ruolo, r: importiVuoti() };
      aggiungiImporti(riga.r, v, esclusi.has(v.id));
      m.set(chiave, riga);
    }
    return [...m.values()].sort((a, b) => b.anno - a.anno || a.ruolo.localeCompare(b.ruolo, "it") * -1);
  });
  const entrambi = $derived(corrente !== null && corrente.ruoli.size > 1);

  function etichettaChiave(c: string): string {
    return c.startsWith("CF:") ? `C.F. ${c.slice(3)}` : `P.IVA ${c}`;
  }
</script>

<div class="rubrica">
  <h1 class="visually-hidden">Clienti e fornitori</h1>
  <aside class="elenco ri-pannello" aria-label="Elenco dei contatti">
    <div class="filtri">
      <div class="gruppo" role="group" aria-label="Ruolo">
        <button class:attivo={ruolo === "tutti"} aria-pressed={ruolo === "tutti"} onclick={() => (ruolo = "tutti")}>Tutti</button>
        <button class:attivo={ruolo === "cliente"} aria-pressed={ruolo === "cliente"} onclick={() => (ruolo = "cliente")}>Clienti</button>
        <button class:attivo={ruolo === "fornitore"} aria-pressed={ruolo === "fornitore"} onclick={() => (ruolo = "fornitore")}>Fornitori</button>
      </div>
      <input class="form-control form-control-sm" type="search" placeholder="Cerca per nome, P.IVA, comune" aria-label="Cerca tra clienti e fornitori" bind:value={ricerca} />
      <div class="date">
        <label>Dal <input class="form-control form-control-sm" type="date" bind:value={dal} /></label>
        <label>Al <input class="form-control form-control-sm" type="date" bind:value={al} /></label>
      </div>
      <div class="d-flex justify-content-between align-items-center">
        <small class="text-secondary-ri">{contatti.length} {contatti.length === 1 ? "contatto" : "contatti"}</small>
        <select class="form-select form-select-sm w-auto" bind:value={ordine} aria-label="Ordina">
          <option value="nome">Nome A-Z</option>
          <option value="totale">Totale IVA inclusa</option>
          <option value="recenti">Più recenti</option>
        </select>
      </div>
    </div>
    <ul class="ri-scroll" aria-label="Clienti e fornitori">
      {#each contatti as c (c.chiave)}
        <li>
          <button class:selezionato={c.chiave === selezionato} aria-current={c.chiave === selezionato ? "true" : undefined} onclick={() => (selezionato = c.chiave)}>
            <span class="avatar-ri" class:fornitore={!c.ruoli.has("cliente")} aria-hidden="true">{iniziali(c.nome)}</span>
            <span class="testo">
              <strong>{c.nome || c.chiave}</strong>
              <small class="text-secondary-ri">
                {[...c.ruoli].map((r) => (r === "cliente" ? "Cliente" : "Fornitore")).join(" e ")} · {c.documenti} doc.
              </small>
            </span>
            <span class="importo" title="Totale IVA inclusa">
              {#if c.ruoli.has("cliente")}<span class="voce-importo">{importo(c.vendite.totale.toFixed(2))}{#if c.ruoli.size > 1}<small>{" "}vendite</small>{/if}</span>{/if}
              {#if c.ruoli.has("fornitore")}<span class="voce-importo">{importo(c.acquisti.totale.toFixed(2))}{#if c.ruoli.size > 1}<small>{" "}acquisti</small>{/if}</span>{/if}
            </span>
          </button>
        </li>
      {:else}
        <li class="nessuno text-secondary-ri">Nessun contatto con questi filtri.</li>
      {/each}
    </ul>
  </aside>

  <section class="scheda ri-scroll">
    {#if corrente}
      <header>
        <span class="avatar-ri grande" class:fornitore={!corrente.ruoli.has("cliente")} aria-hidden="true">{iniziali(corrente.nome)}</span>
        <div>
          <h2 class="h4 mb-1 selezionabile">{corrente.nome}</h2>
          <div class="text-secondary-ri selezionabile">
            {etichettaChiave(corrente.chiave)}{corrente.comune ? ` · ${corrente.comune}` : ""}
          </div>
        </div>
        <button class="btn btn-outline-primary btn-sm ms-auto text-nowrap" onclick={() => onApriDocumenti(corrente.chiave)}>
          <Icona nome="it-list" /> Vedi in elenco
        </button>
      </header>

      <div class="riquadri">
        <div class="riquadro"><span>Documenti</span><strong>{documenti.length}</strong></div>
        {#if corrente.ruoli.has("cliente")}
          <div class="riquadro"><span>Vendite IVA inclusa</span><strong>{importo(corrente.vendite.totale.toFixed(2))}</strong></div>
        {/if}
        {#if corrente.ruoli.has("fornitore")}
          <div class="riquadro"><span>Acquisti IVA inclusa</span><strong>{importo(corrente.acquisti.totale.toFixed(2))}</strong></div>
        {/if}
        <div class="riquadro"><span>Primo</span><strong>{data(corrente.primo)}</strong></div>
        <div class="riquadro"><span>Ultimo</span><strong>{data(corrente.ultimo)}</strong></div>
      </div>

      {#if perAnno.length > 0}
        <h3 class="h6 mt-4">Per anno</h3>
        <table class="table table-sm per-anno">
          <thead>
            <tr><th>Anno</th>{#if entrambi}<th>Tipo</th>{/if}<th class="text-end">Documenti</th><th class="text-end">Imponibile</th><th class="text-end">IVA</th><th class="text-end">Totale IVA inclusa</th></tr>
          </thead>
          <tbody>
            {#each perAnno as { anno, ruolo, r } (`${anno}|${ruolo}`)}
              <tr>
                <td><strong>{anno || "—"}</strong></td>
                {#if entrambi}<td>{ruolo}</td>{/if}
                <td class="text-end">{r.documenti}</td>
                <td class="text-end">{importo(r.imponibile.toFixed(2))}</td>
                <td class="text-end">{importo(r.imposta.toFixed(2))}</td>
                <td class="text-end">{importo(r.totale.toFixed(2))}</td>
              </tr>
            {/each}
          </tbody>
        </table>
        <p class="text-secondary-ri nota-importi">
          Note di credito in negativo; esclusi i documenti presenti più volte, in altra valuta e le comunicazioni TD29.
          Per le integrazioni in inversione contabile conta solo l'imponibile.
        </p>
      {/if}

      <h3 class="h6 mt-4">Documenti</h3>
      <table class="table table-sm table-hover">
        <thead>
          <tr><th>Data</th><th>Numero</th><th>Tipo</th><th>Ruolo</th><th class="text-end">Totale IVA inclusa</th></tr>
        </thead>
        <tbody>
          {#each documenti as v (v.id)}
            <tr onclick={() => onApriDocumento(v)} class="cliccabile">
              <td>{data(v.data)}</td>
              <td>{v.numero}</td>
              <td title={v.tipo_documento}>{v.descrizione_tipo || v.tipo_documento}</td>
              <td>{v.cedente.chiave === corrente.chiave ? "Fornitore" : "Cliente"}</td>
              <td class="text-end">
                {v.totale ? importo(importoConSegno(v).toFixed(2), v.divisa) : ""}
                {#if esclusi.has(v.id)}<div class="escluso">non nei totali: {MOTIVI[esclusi.get(v.id)!]}</div>{/if}
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
    {:else}
      <div class="vuoto text-secondary-ri">
        <Icona nome="it-user" dimensione="lg" />
        <p class="mt-3">
          Seleziona un contatto per vedere i documenti.<br />
          {#if propri.size === 0}
            Imposta la tua partita IVA nelle impostazioni per separare clienti e fornitori da te stesso.
          {/if}
        </p>
      </div>
    {/if}
  </section>
</div>

<style>
  .voce-importo {
    display: block;
    text-align: right;
  }
  .voce-importo small {
    font-weight: 400;
    color: var(--ri-testo-2);
  }
  .escluso {
    font-size: 0.75rem;
    color: var(--ri-testo-2);
  }
  .nota-importi {
    font-size: 0.8rem;
  }
  .rubrica {
    display: grid;
    grid-template-columns: 380px 1fr;
    height: 100%;
    min-height: 0;
  }
  .elenco {
    display: flex;
    flex-direction: column;
    border-right: 1px solid var(--ri-bordo);
    min-height: 0;
  }
  .filtri {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
    padding: 0.75rem;
    border-bottom: 1px solid var(--ri-bordo);
  }
  .gruppo {
    display: flex;
    border: 1px solid var(--ri-primario);
    border-radius: 6px;
    overflow: hidden;
  }
  .gruppo button {
    flex: 1;
    border: 0;
    background: none;
    color: var(--ri-primario);
    font-weight: 600;
    padding: 0.3rem;
    font-size: 0.9rem;
  }
  .gruppo button.attivo {
    background: var(--ri-primario);
    color: #fff;
  }
  .date {
    display: flex;
    gap: 0.5rem;
  }
  .date label {
    flex: 1;
    font-size: 0.8rem;
    color: var(--ri-testo-2);
    display: flex;
    align-items: center;
    gap: 0.3rem;
    position: static;
    transform: none;
    width: auto;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    flex: 1;
  }
  li button {
    display: flex;
    align-items: center;
    gap: 0.6rem;
    width: 100%;
    border: 0;
    background: none;
    color: inherit;
    text-align: left;
    padding: 0.55rem 0.75rem 0.55rem 0.9rem;
    border: 0 !important;
  }
  li {
    border-bottom: 1px solid var(--ri-bordo);
  }
  li button:focus:not(:focus-visible) {
    box-shadow: none !important;
    outline: none !important;
  }
  li button.selezionato:focus:not(:focus-visible) {
    box-shadow: inset 3px 0 0 var(--ri-primario) !important;
  }
  .elenco li > button:focus:not([data-focus-mouse="true"]) {
    box-shadow: inset 0 0 0 3px var(--ri-primario) !important;
  }
  li button:hover {
    background: var(--ri-sfondo);
  }
  li button.selezionato {
    background: var(--ri-selezione);
    box-shadow: inset 3px 0 0 var(--ri-primario);
  }
  .testo {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    line-height: 1.25;
  }
  .testo strong {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 0.92rem;
  }
  .importo {
    font-size: 0.85rem;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }
  .nessuno {
    padding: 1rem;
  }
  .avatar-ri {
    flex: none;
    width: 36px;
    height: 36px;
    border-radius: 50%;
    background: #d6e8fa;
    color: var(--ri-primario-scuro);
    display: flex;
    align-items: center;
    justify-content: center;
    font-weight: 700;
    font-size: 0.85rem;
  }
  .avatar-ri.fornitore {
    background: #d9f2e6;
    color: #006644;
  }
  .avatar-ri.grande {
    width: 56px;
    height: 56px;
    font-size: 1.2rem;
  }
  .scheda {
    padding: 1.5rem 2rem;
    min-height: 0;
  }
  header {
    display: flex;
    align-items: center;
    gap: 1rem;
  }
  .riquadri {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 0.75rem;
    margin-top: 1.25rem;
  }
  .riquadro {
    background: var(--ri-pannello);
    border: 1px solid var(--ri-bordo);
    border-radius: 8px;
    padding: 0.75rem 1rem;
    display: flex;
    flex-direction: column;
  }
  .riquadro span {
    font-size: 0.8rem;
    color: var(--ri-testo-2);
  }
  .riquadro strong {
    font-size: 1.15rem;
  }
  .per-anno {
    font-size: 0.88rem;
    font-variant-numeric: tabular-nums;
    max-width: 640px;
    color: var(--ri-testo);
  }
  .table {
    font-size: 0.9rem;
    color: var(--ri-testo);
  }
  .cliccabile {
    cursor: pointer;
  }
  .vuoto {
    height: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    text-align: center;
  }
  .vuoto :global(.icon) {
    fill: var(--ri-testo-2);
  }
  @media (max-width: 900px) {
    .rubrica {
      grid-template-columns: 1fr;
      grid-template-rows: minmax(10rem, 40%) 1fr;
    }
  }
</style>
