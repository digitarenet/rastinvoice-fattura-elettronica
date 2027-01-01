<!--
  Copyright (c) 2026 Andrea Re - info@digitare.net
  Autore: Andrea Re @ 2026 - info@digitare.net

  Statistiche globali: vendite, acquisti e differenza, IVA a debito e a credito
  per periodo (o soglia dei ricavi per i regimi senza IVA), ritenute, bollo
  per trimestre, riepilogo per aliquota e natura, ultimi 12 mesi, andamento
  per mese o per anno e classifica di clienti e fornitori.
-->
<script lang="ts">
  import { untrack } from "svelte";
  import type { Voce } from "../lib/api";
  import {
    SOGLIA_FORFETTARIO,
    SOGLIA_TERZO_SETTORE,
    SOGLIA_FORFETTARIO_REDDITI,
    esitoForfettario,
    breve,
    calcola,
    euro,
    type PerControparte,
    type PeriodoIva,
  } from "../lib/statistiche";
  import { data } from "../lib/formato";
  import Icona from "./Icona.svelte";

  let {
    voci,
    propri,
    onApriImpostazioni,
    onMostraContatto,
  }: {
    voci: Voce[];
    propri: Set<string>;
    onApriImpostazioni: () => void;
    onMostraContatto: (chiave: string) => void;
  } = $props();

  // Anno mostrato: inizialmente il più recente.
  let anno = $state<number | null>(
    untrack(() => {
      const a = voci.map((v) => v.anno).filter((x) => x > 0);
      return a.length ? Math.max(...a) : null;
    }),
  );
  const s = $derived(calcola(voci, propri, anno));
  // Le integrazioni in inversione contabile stanno sia a debito sia a credito.
  const debito = $derived(s.emesse.imposta + s.autofatture + s.inversione);
  const credito = $derived(s.ricevute.imposta + s.inversione);
  const saldoIva = $derived(debito - s.emesse.scissione - credito);
  const soglia = $derived(s.regime === "forfettario" ? SOGLIA_FORFETTARIO : s.regime === "terzo-settore" ? SOGLIA_TERZO_SETTORE : 0);
  const quota = $derived(soglia ? Math.round((s.ricavi / soglia) * 100) : 0);
  const esclusi = $derived(s.esclusi.duplicati + s.esclusi.valuta + s.esclusi.comunicazioni);
  const NOMI_REGIME: Record<string, string> = {
    forfettario: "Regime forfettario",
    "terzo-settore": "Forfettario del Terzo settore",
    minimi: "Regime dei minimi",
    franchigia: "Franchigia IVA transfrontaliera",
  };
  const CODICI_REGIME: Record<string, string> = { forfettario: "RF19", "terzo-settore": "RF21", minimi: "RF02", franchigia: "RF20" };

  // IVA per mese o raggruppata per trimestre (solo con un anno scelto).
  let trimestrale = $state(true);
  const periodiIva = $derived.by((): PeriodoIva[] => {
    if (anno === null || !trimestrale) return s.iva;
    return [0, 1, 2, 3].map((t) => ({
      etichetta: `${t + 1}° trimestre`,
      debito: s.iva.slice(t * 3, t * 3 + 3).reduce((a, p) => a + p.debito, 0),
      credito: s.iva.slice(t * 3, t * 3 + 3).reduce((a, p) => a + p.credito, 0),
    }));
  });
  // Nel forfettario l'IVA sugli acquisti non si detrae: è un costo come il resto della fattura.
  const differenza = $derived(s.emesse.imponibile - (s.forfettario ? s.ricevute.totale : s.ricevute.imponibile));

  let tuttiClienti = $state(false);
  let tuttiFornitori = $state(false);
  let tabellaGrafico = $state(false);

  // Grafico a barre affiancate (imponibile emesse/ricevute per periodo).
  const ALTEZZA = 220;
  const MARGINE_SX = 52;
  const MARGINE_BASSO = 24;
  let larghezza = $state(700);
  let sopra = $state<number | null>(null);
  // Fondo scala arrotondato a un valore "tondo" (1, 2, 2,5 o 5 per una potenza di 10).
  function tondo(n: number): number {
    if (n <= 0) return 0;
    const p = 10 ** Math.floor(Math.log10(n));
    for (const f of [1, 2, 2.5, 5, 10]) if (n <= f * p) return f * p;
    return 10 * p;
  }
  const massimo = $derived(tondo(Math.max(1, ...s.periodi.flatMap((p) => [p.emesse, p.ricevute]))));
  const minimo = $derived(-tondo(-Math.min(0, ...s.periodi.flatMap((p) => [p.emesse, p.ricevute]))));
  const scala = $derived((n: number) => ((massimo - n) / (massimo - minimo)) * (ALTEZZA - MARGINE_BASSO - 8) + 8);
  const tacche = $derived([0, 0.2, 0.4, 0.6, 0.8, 1].map((f) => minimo + (massimo - minimo) * f));
  const gruppo = $derived((larghezza - MARGINE_SX) / Math.max(1, s.periodi.length));
  const barra = $derived(Math.max(4, Math.min(28, gruppo * 0.32)));

  function percentuale(c: PerControparte, elenco: PerControparte[]): number {
    const max = Math.max(...elenco.map((x) => Math.abs(x.imponibile)), 1);
    return (Math.abs(c.imponibile) / max) * 100;
  }
</script>

<section class="statistiche ri-scroll">
  <header class="intestazione">
    <div>
      <h1 class="h4 mb-1">Statistiche</h1>
      <p class="text-secondary-ri mb-0">
        Valori indicativi calcolati dalle fatture lette: non sostituiscono i registri IVA né la liquidazione periodica.
      </p>
    </div>
    <label class="scelta-anno">
      <span>Periodo</span>
      <select class="form-select form-select-sm" bind:value={anno}>
        <option value={null}>Tutti gli anni</option>
        {#each [...s.anni].reverse() as a (a)}<option value={a}>{a}</option>{/each}
      </select>
    </label>
  </header>

  {#if propri.size === 0}
    <div class="callout-ri">
      <Icona nome="it-info-circle" />
      <div>
        <strong>Indica la tua partita IVA</strong> per distinguere fatture emesse (fatturato, IVA a debito) e ricevute
        (acquisti, IVA a credito).
        <button class="btn btn-link btn-xs p-0" onclick={onApriImpostazioni}>Vai alle impostazioni</button>
      </div>
    </div>
  {:else}
    {#if esclusi > 0}
      <p class="text-secondary-ri nota-esclusi">
        Non conteggiati:
        {[
          s.esclusi.duplicati ? `${s.esclusi.duplicati} ${s.esclusi.duplicati === 1 ? "documento presente" : "documenti presenti"} più volte` : "",
          s.esclusi.valuta ? `${s.esclusi.valuta} in valuta diversa dall'euro` : "",
          s.esclusi.comunicazioni ? `${s.esclusi.comunicazioni} ${s.esclusi.comunicazioni === 1 ? "comunicazione" : "comunicazioni"} TD29` : "",
        ].filter(Boolean).join(" · ")}.
      </p>
    {/if}
    <h2 class="h6 titolo-gruppo">Vendite e acquisti</h2>
    <div class="riquadri">
      <div class="riquadro">
        <span class="etichetta"><span class="punto emesse"></span>Vendite (senza IVA)</span>
        <strong class="valore">€ {euro(s.emesse.imponibile)}</strong>
        <span class="dettaglio">
          {#if s.forfettario}{s.emesse.documenti} fatture emesse · totale € {euro(s.emesse.totale)}{:else}con IVA € {euro(s.emesse.totale)} · {s.emesse.documenti} documenti emessi{/if}
        </span>
      </div>
      <div class="riquadro">
        <span class="etichetta"><span class="punto ricevute"></span>Acquisti (senza IVA)</span>
        <strong class="valore">€ {euro(s.ricevute.imponibile)}</strong>
        <span class="dettaglio">con IVA € {euro(s.ricevute.totale)} · {s.ricevute.documenti} documenti ricevuti</span>
      </div>
      <div class="riquadro">
        <span class="etichetta">Differenza</span>
        <strong class="valore">€ {euro(differenza)}</strong>
        <span class="dettaglio">
          {#if s.forfettario}
            vendite − acquisti con IVA, perché nel forfettario l'IVA sugli acquisti è un costo
          {:else}
            vendite − acquisti, senza IVA · con IVA € {euro(s.emesse.totale - s.ricevute.totale)}
          {/if}
        </span>
      </div>
      <div class="riquadro">
        <span class="etichetta">Ultimi 12 mesi</span>
        <strong class="valore">€ {euro(s.ultimi12)}</strong>
        <span class="dettaglio">
          vendite senza IVA dal {data(s.inizio12)} a oggi · media mensile € {euro(s.ultimi12 / 12)}
        </span>
      </div>
    </div>

    {#if s.forfettario}
      <h2 class="h6 titolo-gruppo">{NOMI_REGIME[s.regime]}</h2>
      <p class="text-secondary-ri nota-gruppo">
        Riconosciuto dalle tue fatture emesse (regime fiscale {CODICI_REGIME[s.regime]}): le vendite sono senza IVA, quindi i
        riquadri dell'IVA a debito e del saldo non sono mostrati.
      </p>
      <div class="riquadri">
        {#if anno !== null && soglia}
          <div class="riquadro largo">
            <span class="etichetta">Soglia dei ricavi {anno}</span>
            <strong class="valore">{quota}% di € {euro(soglia)}</strong>
            <div class="soglia" role="img" aria-label="{quota}% della soglia">
              <span class:oltre={s.ricavi > soglia} style="width: {Math.min(100, Math.max(0, quota))}%"></span>
            </div>
            <span class="dettaglio">
              Ricavi € {euro(s.ricavi)}{#if s.emesse.contributi}{" "}(senza € {euro(s.emesse.contributi)} di contributi integrativi){/if}.
              {#if s.ricavi > soglia}
                {s.regime === "forfettario" ? esitoForfettario(anno, s.ricavi) : "Oltre la soglia."}
              {:else}
                Restano € {euro(soglia - s.ricavi)} prima della soglia.
              {/if}
              {#if s.regime === "forfettario" && anno >= 2026}
                Per le imposte sui redditi la soglia è € {euro(SOGLIA_FORFETTARIO_REDDITI)}{anno === 2026 ? " già sui ricavi del 2026" : ""}.
              {/if}
              Calcolo per data fattura, mentre le soglie si misurano sugli incassi: verifica con il tuo commercialista.
            </span>
          </div>
        {/if}
        <div class="riquadro">
          <span class="etichetta">IVA pagata sugli acquisti</span>
          <strong class="valore">€ {euro(s.ricevute.imposta)}</strong>
          <span class="dettaglio">non detraibile, è un costo</span>
        </div>
        {#if s.inversione || s.autofatture}
          <div class="riquadro">
            <span class="etichetta">IVA da versare</span>
            <strong class="valore">€ {euro(s.inversione + s.autofatture)}</strong>
            <span class="dettaglio">integrazioni in inversione contabile e autofatture, con F24 entro il 16 del mese dopo</span>
          </div>
        {/if}
      </div>
    {:else}
      <h2 class="h6 titolo-gruppo">IVA</h2>
      <div class="riquadri">
        <div class="riquadro">
          <span class="etichetta">IVA a debito</span>
          <strong class="valore">€ {euro(debito)}</strong>
          <span class="dettaglio">
            {[
              s.emesse.scissione ? `di cui € ${euro(s.emesse.scissione)} in scissione dei pagamenti` : "",
              s.emesse.differita ? `€ ${euro(s.emesse.differita)} ad esigibilità differita` : "",
              s.inversione ? `€ ${euro(s.inversione)} da integrazioni in inversione contabile` : "",
              s.autofatture ? `€ ${euro(s.autofatture)} da autofatture` : "",
            ].filter(Boolean).join(" · ") || "sulle fatture emesse"}
          </span>
        </div>
        <div class="riquadro">
          <span class="etichetta">IVA a credito</span>
          <strong class="valore">€ {euro(credito)}</strong>
          <span class="dettaglio">
            {s.inversione ? `di cui € ${euro(s.inversione)} da integrazioni in inversione contabile` : "sulle fatture ricevute, se detraibile"}
          </span>
        </div>
        <div class="riquadro">
          <span class="etichetta">Saldo IVA indicativo</span>
          <strong class="valore">€ {euro(Math.abs(saldoIva))}</strong>
          <span class="dettaglio">{saldoIva >= 0 ? "a debito" : "a credito"} (debito − scissione − credito)</span>
        </div>
      </div>
    {/if}

    {#if s.emesse.ritenute || s.ricevute.ritenute || s.emesse.scissione}
      <h2 class="h6 titolo-gruppo">Incassi e ritenute</h2>
      <div class="riquadri">
        <div class="riquadro">
          <span class="etichetta">Netto da incassare</span>
          <strong class="valore">€ {euro(s.emesse.totale - s.emesse.ritenute - s.emesse.scissione)}</strong>
          <span class="dettaglio">totale emesse senza ritenute e IVA in scissione</span>
        </div>
        {#if s.emesse.ritenute}
          <div class="riquadro">
            <span class="etichetta">Ritenute subite</span>
            <strong class="valore">€ {euro(s.emesse.ritenute)}</strong>
            <span class="dettaglio">trattenute dai clienti, da scomputare in dichiarazione</span>
          </div>
        {/if}
        {#if s.ricevute.ritenute}
          <div class="riquadro">
            <span class="etichetta">Ritenute da versare</span>
            <strong class="valore">€ {euro(s.ricevute.ritenute)}</strong>
            <span class="dettaglio">sulle fatture ricevute, con F24 entro il 16 del mese dopo il pagamento</span>
          </div>
        {/if}
      </div>
    {/if}

    {#if !s.forfettario && (debito || credito)}
      <div class="pannello">
        <div class="titolo-pannello">
          <h2 class="h6 mb-0">IVA {anno === null ? "per anno" : `nel ${anno}`}</h2>
          {#if anno !== null}
            <button class="btn btn-link btn-xs p-0" aria-pressed={!trimestrale} onclick={() => (trimestrale = !trimestrale)}>
              {trimestrale ? "Mostra per mese" : "Mostra per trimestre"}
            </button>
          {/if}
        </div>
        <table class="table table-sm tabella-dati">
          <caption class="visually-hidden">IVA a debito e a credito per periodo</caption>
          <thead><tr><th>Periodo</th><th class="num">A debito</th><th class="num">A credito</th><th class="num">Saldo</th></tr></thead>
          <tbody>
            {#each periodiIva as p (p.etichetta)}
              {@const saldo = p.debito - p.credito}
              <tr>
                <td>{p.etichetta}</td>
                <td class="num">€ {euro(p.debito)}</td>
                <td class="num">€ {euro(p.credito)}</td>
                <td class="num">€ {euro(Math.abs(saldo))} {saldo > 0.004 ? "a debito" : saldo < -0.004 ? "a credito" : ""}</td>
              </tr>
            {/each}
          </tbody>
        </table>
        <p class="text-secondary-ri nota-tabella mb-0">
          Per data del documento, senza IVA in scissione. Le fatture ricevute si detraggono dal mese in cui sono arrivate,
          che può essere successivo; gli acconti versati non sono considerati.
        </p>
      </div>
    {/if}

    <div class="pannello">
      <div class="titolo-pannello">
        <h2 class="h6 mb-0">Imponibile {anno === null ? "per anno" : `per mese nel ${anno}`}</h2>
        <div class="legenda" aria-hidden={tabellaGrafico}>
          <span><span class="punto emesse"></span>Emesse</span>
          <span><span class="punto ricevute"></span>Ricevute</span>
          <button class="btn btn-link btn-xs p-0" aria-pressed={tabellaGrafico} onclick={() => (tabellaGrafico = !tabellaGrafico)}>
            {tabellaGrafico ? "Mostra grafico" : "Mostra tabella"}
          </button>
        </div>
      </div>
      {#if tabellaGrafico}
        <table class="table table-sm tabella-dati">
          <caption class="visually-hidden">Imponibile delle fatture emesse e ricevute per periodo</caption>
          <thead><tr><th>Periodo</th><th class="num">Emesse</th><th class="num">Ricevute</th></tr></thead>
          <tbody>
            {#each s.periodi as p (p.etichetta)}
              <tr><td>{p.etichetta}</td><td class="num">€ {euro(p.emesse)}</td><td class="num">€ {euro(p.ricevute)}</td></tr>
            {/each}
          </tbody>
        </table>
      {:else}
        <div class="grafico" bind:clientWidth={larghezza}>
          <svg width={larghezza} height={ALTEZZA} role="img" aria-label="Grafico a barre dell'imponibile di emesse e ricevute per periodo: i valori sono nella tabella, pulsante Mostra tabella">
            {#each tacche as t (t)}
              <line class="griglia" x1={MARGINE_SX} x2={larghezza} y1={scala(t)} y2={scala(t)} />
              <text class="asse" x={MARGINE_SX - 8} y={scala(t) + 4} text-anchor="end">{breve(t)}</text>
            {/each}
            <line class="base" x1={MARGINE_SX} x2={larghezza} y1={scala(0)} y2={scala(0)} />
            {#each s.periodi as p, i (p.etichetta)}
              {@const x = MARGINE_SX + i * gruppo + gruppo / 2}
              <g
                role="presentation"
                onmouseenter={() => (sopra = i)}
                onmouseleave={() => (sopra = null)}
              >
                <rect class="bersaglio" x={x - gruppo / 2} y="0" width={gruppo} height={ALTEZZA - MARGINE_BASSO} />
                <rect class="barra emesse" x={x - barra - 1} width={barra} y={Math.min(scala(p.emesse), scala(0))}
                  height={Math.max(p.emesse === 0 ? 0 : 1, Math.abs(scala(0) - scala(p.emesse)))} rx="3" />
                <rect class="barra ricevute" x={x + 1} width={barra} y={Math.min(scala(p.ricevute), scala(0))}
                  height={Math.max(p.ricevute === 0 ? 0 : 1, Math.abs(scala(0) - scala(p.ricevute)))} rx="3" />
                <text class="asse" x={x} y={ALTEZZA - 6} text-anchor="middle">{p.etichetta}</text>
              </g>
            {/each}
          </svg>
          {#if sopra !== null && s.periodi[sopra]}
            {@const p = s.periodi[sopra]}
            <div class="suggerimento" style="left: {Math.min(larghezza - 190, MARGINE_SX + sopra * gruppo + gruppo / 2 + 12)}px">
              <strong>{p.etichetta}</strong>
              <div><span class="punto emesse"></span>Emesse € {euro(p.emesse)}</div>
              <div><span class="punto ricevute"></span>Ricevute € {euro(p.ricevute)}</div>
            </div>
          {/if}
        </div>
      {/if}
    </div>

    <div class="colonne">
      {#each [{ titolo: "Vendite per aliquota e natura", righe: s.aliquoteEmesse }, { titolo: "Acquisti per aliquota e natura", righe: s.aliquoteRicevute }] as r (r.titolo)}
        <div class="pannello">
          <div class="titolo-pannello"><h2 class="h6 mb-0">{r.titolo}</h2></div>
          {#if r.righe.length === 0}
            <p class="text-secondary-ri mb-0">Nessun documento nel periodo.</p>
          {:else}
            <table class="table table-sm tabella-dati">
              <thead><tr><th>Aliquota o natura</th><th class="num">Imponibile</th><th class="num">Imposta</th></tr></thead>
              <tbody>
                {#each r.righe as riga (riga.chiave)}
                  <tr><td>{riga.etichetta}</td><td class="num">{euro(riga.imponibile)}</td><td class="num">{euro(riga.imposta)}</td></tr>
                {/each}
              </tbody>
            </table>
          {/if}
        </div>
      {/each}
    </div>

    {#if s.bollo.length}
      <div class="pannello">
        <div class="titolo-pannello"><h2 class="h6 mb-0">Imposta di bollo sulle fatture emesse nel {anno}</h2></div>
        <table class="table table-sm tabella-dati">
          <thead><tr><th>Trimestre</th><th class="num">Fatture</th><th class="num">Importo</th><th class="num">Versamento entro</th></tr></thead>
          <tbody>
            {#each s.bollo as b (b.trimestre)}
              <tr>
                <td>{b.trimestre}° trimestre</td>
                <td class="num">{b.documenti}</td>
                <td class="num">€ {euro(b.importo)}</td>
                <td class="num">{b.importo ? data(b.scadenza) : "—"}</td>
              </tr>
            {/each}
          </tbody>
        </table>
        <p class="text-secondary-ri nota-tabella mb-0">
          Bollo virtuale indicato nelle fatture. Sotto € {euro(5000)} il primo trimestre si versa con il secondo, e i primi due
          con il terzo; se la scadenza è festiva slitta al primo giorno lavorativo. L'importo esatto è nell'area Fatture e
          Corrispettivi.
        </p>
      </div>
    {/if}

    <div class="colonne">
      {#each [{ titolo: "Clienti", elenco: s.clienti, tutti: tuttiClienti, classe: "emesse", iva: "IVA a debito" }, { titolo: "Fornitori", elenco: s.fornitori, tutti: tuttiFornitori, classe: "ricevute", iva: "IVA a credito" }] as blocco (blocco.titolo)}
        <div class="pannello">
          <div class="titolo-pannello">
            <h2 class="h6 mb-0">{blocco.titolo} <span class="text-secondary-ri">· {blocco.elenco.length}</span></h2>
          </div>
          {#if blocco.elenco.length === 0}
            <p class="text-secondary-ri mb-0">Nessun documento nel periodo.</p>
          {:else}
            <table class="table table-sm classifica">
              <thead>
                <tr><th>Nome</th><th class="num">Doc.</th><th class="num">Imponibile</th><th class="num">{blocco.iva}</th><th class="num">Totale</th></tr>
              </thead>
              <tbody>
                {#each blocco.tutti ? blocco.elenco : blocco.elenco.slice(0, 10) as c (c.chiave + c.nome)}
                  <!-- tutta la riga è cliccabile; da tastiera si usa il pulsante col nome -->
                  <tr class="riga-contatto" onclick={() => onMostraContatto(c.chiave)}>
                    <td>
                      <button class="btn btn-link btn-xs p-0 text-start nome-contatto" title="Mostra i documenti" onclick={(e) => { e.stopPropagation(); onMostraContatto(c.chiave); }}>{c.nome}</button>
                      <div class="quota" aria-hidden="true"><span class="{blocco.classe}" style="width: {percentuale(c, blocco.elenco)}%"></span></div>
                    </td>
                    <td class="num">{c.documenti}</td>
                    <td class="num">{euro(c.imponibile)}</td>
                    <td class="num">{euro(c.imposta)}</td>
                    <td class="num">{euro(c.totale)}</td>
                  </tr>
                {/each}
              </tbody>
            </table>
            {#if blocco.elenco.length > 10}
              <button class="btn btn-link btn-xs p-0" onclick={() => (blocco.titolo === "Clienti" ? (tuttiClienti = !tuttiClienti) : (tuttiFornitori = !tuttiFornitori))}>
                {blocco.tutti ? "Mostra i primi 10" : `Mostra tutti (${blocco.elenco.length})`}
              </button>
            {/if}
          {/if}
        </div>
      {/each}
    </div>
  {/if}
</section>

<style>
  /* Nomi senza sottolineatura per leggibilità: riga evidenziata al passaggio del mouse */
  .riga-contatto {
    cursor: pointer;
  }
  .riga-contatto:hover > td {
    /* Bootstrap colora le celle con un box-shadow interno */
    box-shadow: inset 0 0 0 9999px #e6f0fa;
  }
  .nome-contatto {
    text-decoration: none;
    color: #1a1a1a;
    font-weight: 600;
  }
  .riga-contatto:hover .nome-contatto,
  .nome-contatto:focus-visible {
    color: #0066cc;
    text-decoration: underline;
  }
  .statistiche {
    height: 100%;
    overflow: auto;
    padding: 1.5rem 2rem 3rem;
    --serie-emesse: #0066cc;
    --serie-ricevute: #c26a00;
  }
  .intestazione {
    display: flex;
    justify-content: space-between;
    align-items: flex-end;
    gap: 1rem;
    margin-bottom: 1.25rem;
    flex-wrap: wrap;
  }
  .intestazione p {
    font-size: 0.88rem;
  }
  .scelta-anno {
    display: flex;
    flex-direction: column;
    font-size: 0.8rem;
    font-weight: 600;
    color: var(--ri-testo-2);
    min-width: 11rem;
  }
  .callout-ri {
    display: flex;
    gap: 0.75rem;
    align-items: flex-start;
    background: var(--ri-pannello);
    border: 1px solid var(--ri-bordo);
    border-left: 4px solid var(--ri-primario);
    padding: 1rem;
    border-radius: 4px;
  }
  .callout-ri :global(.icon) {
    fill: var(--ri-primario);
    flex: none;
  }
  .titolo-gruppo {
    margin: 0 0 0.5rem;
    font-size: 0.85rem;
    text-transform: uppercase;
    letter-spacing: 0.03em;
    color: #455a64;
  }
  .nota-gruppo {
    font-size: 0.85rem;
    margin: -0.25rem 0 0.5rem;
  }
  .nota-esclusi {
    font-size: 0.85rem;
    margin: -0.5rem 0 1rem;
  }
  .nota-tabella {
    font-size: 0.8rem;
  }
  .riquadro.largo {
    grid-column: span 2;
  }
  .soglia {
    height: 8px;
    border-radius: 4px;
    background: #e3e8ec;
    margin: 0.35rem 0;
    overflow: hidden;
  }
  .soglia span {
    display: block;
    height: 100%;
    border-radius: 4px;
    background: #0066cc;
  }
  .soglia span.oltre {
    background: #a66300;
  }
  .riquadri {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(190px, 1fr));
    gap: 0.75rem;
    margin-bottom: 1rem;
  }
  .riquadro {
    display: flex;
    flex-direction: column;
    gap: 0.15rem;
    background: var(--ri-pannello);
    border: 1px solid var(--ri-bordo);
    border-radius: 6px;
    padding: 0.85rem 1rem;
  }
  .etichetta {
    font-size: 0.78rem;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.03em;
    color: var(--ri-testo-2);
  }
  .valore {
    font-size: 1.35rem;
    font-variant-numeric: tabular-nums;
    color: var(--ri-testo);
  }
  .dettaglio {
    font-size: 0.8rem;
    color: var(--ri-testo-2);
  }
  .pannello {
    background: var(--ri-pannello);
    border: 1px solid var(--ri-bordo);
    border-radius: 6px;
    padding: 1rem 1.25rem;
    margin-bottom: 1rem;
    min-width: 0;
  }
  .titolo-pannello {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 1rem;
    margin-bottom: 0.75rem;
    flex-wrap: wrap;
  }
  .legenda {
    display: flex;
    gap: 1rem;
    align-items: center;
    font-size: 0.82rem;
    color: var(--ri-testo-2);
  }
  .punto {
    display: inline-block;
    width: 10px;
    height: 10px;
    border-radius: 2px;
    margin-right: 0.35rem;
    vertical-align: baseline;
  }
  .punto.emesse,
  .quota .emesse {
    background: var(--serie-emesse);
  }
  .punto.ricevute,
  .quota .ricevute {
    background: var(--serie-ricevute);
  }
  .grafico {
    position: relative;
    width: 100%;
  }
  svg {
    display: block;
  }
  .griglia {
    stroke: var(--ri-bordo);
    stroke-width: 1;
  }
  .base {
    stroke: var(--ri-testo-2);
    stroke-width: 1;
  }
  .asse {
    font-size: 11px;
    fill: var(--ri-testo-2);
  }
  .bersaglio {
    fill: transparent;
  }
  g:hover .bersaglio {
    fill: color-mix(in srgb, var(--ri-primario) 6%, transparent);
  }
  .barra.emesse {
    fill: var(--serie-emesse);
  }
  .barra.ricevute {
    fill: var(--serie-ricevute);
  }
  .suggerimento {
    position: absolute;
    top: 8px;
    width: 180px;
    background: var(--ri-pannello);
    border: 1px solid var(--ri-bordo);
    box-shadow: 0 4px 14px rgb(0 0 0 / 0.12);
    border-radius: 4px;
    padding: 0.5rem 0.65rem;
    font-size: 0.8rem;
    pointer-events: none;
    font-variant-numeric: tabular-nums;
  }
  .colonne {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(420px, 1fr));
    gap: 1rem;
  }
  .classifica,
  .tabella-dati {
    font-size: 0.85rem;
    color: var(--ri-testo);
    margin-bottom: 0.5rem;
  }
  .num {
    text-align: right;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }
  .quota {
    height: 4px;
    background: var(--ri-sfondo);
    border-radius: 2px;
    margin-top: 0.2rem;
    max-width: 220px;
  }
  .quota span {
    display: block;
    height: 100%;
    border-radius: 2px;
  }
</style>
