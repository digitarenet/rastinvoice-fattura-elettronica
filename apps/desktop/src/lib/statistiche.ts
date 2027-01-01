// Copyright (c) 2026 Andrea Re - info@digitare.net
// Autore: Andrea Re @ 2026 - info@digitare.net
//
// Statistiche sui documenti: fatturato, acquisti e IVA per anno, mese e
// controparte, riepilogo per aliquota e natura, ritenute e imposta di bollo.
// Le note di credito riducono i totali; i duplicati, i documenti in altra
// valuta e le comunicazioni TD29 sono esclusi. Le integrazioni in inversione
// contabile (TD16-TD19, TD22) valgono sia a debito sia a credito. Valori
// indicativi: non sostituiscono i registri IVA né la liquidazione periodica.

import type { RigaIva, Voce } from "./api";
import { controparte, direzione } from "./archivio";

export interface Somme {
  documenti: number;
  imponibile: number;
  imposta: number;
  totale: number;
  /** IVA in scissione dei pagamenti (versata dal cliente pubblico). */
  scissione: number;
  /** IVA ad esigibilità differita (incassata o pagata più avanti). */
  differita: number;
  ritenute: number;
  /** Contributi integrativi delle casse professionali. */
  contributi: number;
}

export interface PerControparte extends Somme {
  chiave: string;
  nome: string;
}

/** Riga del riepilogo per aliquota o natura. */
export interface RigaRiepilogo {
  chiave: string;
  etichetta: string;
  imponibile: number;
  imposta: number;
}

/** Periodo del riepilogo IVA (mese o anno). */
export interface PeriodoIva {
  etichetta: string;
  debito: number;
  credito: number;
}

/** Imposta di bollo virtuale delle fatture emesse in un trimestre. */
export interface TrimestreBollo {
  trimestre: number;
  documenti: number;
  importo: number;
  /** Scadenza ordinaria del versamento (ISO). */
  scadenza: string;
}

/** Regimi senza IVA sulle vendite riconosciuti dal codice RF. */
export type Regime = "ordinario" | "forfettario" | "terzo-settore" | "minimi" | "franchigia";

export interface Statistiche {
  emesse: Somme;
  ricevute: Somme;
  /** IVA delle integrazioni in inversione contabile, a debito e a credito. */
  inversione: number;
  /** IVA delle autofatture per autoconsumo, omaggi e splafonamento (a debito). */
  autofatture: number;
  /** Per mese (indice 0-11) se è scelto un anno, altrimenti per anno. */
  periodi: { etichetta: string; emesse: number; ricevute: number }[];
  /** IVA a debito e a credito per mese (anno scelto) o per anno. */
  iva: PeriodoIva[];
  aliquoteEmesse: RigaRiepilogo[];
  aliquoteRicevute: RigaRiepilogo[];
  /** Bollo delle fatture emesse per trimestre: solo con un anno scelto. */
  bollo: TrimestreBollo[];
  clienti: PerControparte[];
  fornitori: PerControparte[];
  anni: number[];
  /** Regime prevalente delle fatture emesse nel periodo. */
  regime: Regime;
  /** Vero se le vendite sono senza IVA (forfettario, minimi, franchigia). */
  forfettario: boolean;
  /** Ricavi e compensi per la soglia: vendite senza contributi integrativi. */
  ricavi: number;
  /** Imponibile delle fatture emesse negli ultimi 12 mesi, a prescindere dal periodo scelto. */
  ultimi12: number;
  /** Data da cui partono gli ultimi 12 mesi (ISO). */
  inizio12: string;
  /** Documenti non conteggiati. */
  esclusi: { duplicati: number; valuta: number; comunicazioni: number };
}

/** Soglia dei ricavi del regime forfettario (art. 1, c. 54, legge 190/2014). */
export const SOGLIA_FORFETTARIO = 85_000;
/** Dal 2027 (legge di bilancio 2027, art. 232 e 238 TUIR): soglia per le imposte sui redditi. */
export const SOGLIA_FORFETTARIO_REDDITI = 100_000;
/** Dal 2027: uscita immediata ai fini delle imposte sui redditi. */
export const SOGLIA_USCITA_REDDITI = 115_000;
/** Uscita immediata ai fini IVA (fino al 2026 anche per le imposte sui redditi). */
export const SOGLIA_USCITA_IVA = 100_000;

const e = (n: number) => `€ ${n.toLocaleString("it-IT")}`;

/**
 * Conseguenze indicative del superamento delle soglie del regime
 * forfettario (RF19) per i ricavi dell'anno indicato. Dal 2027 la soglia per
 * le imposte sui redditi (100.000 euro, uscita immediata oltre 115.000) è
 * separata da quella IVA (85.000 euro, uscita immediata oltre 100.000); la
 * soglia dei 100.000 euro vale già sui ricavi del 2026 per restare nel regime
 * nel 2027.
 */
export function esitoForfettario(anno: number, ricavi: number): string {
  const dopo = anno + 1;
  if (ricavi <= SOGLIA_FORFETTARIO) return "";
  if (anno >= 2027) {
    if (ricavi <= SOGLIA_FORFETTARIO_REDDITI)
      return `Oltre ${e(SOGLIA_FORFETTARIO)}: forfettario per le imposte sui redditi, ma IVA in fattura dal ${dopo}.`;
    if (ricavi <= SOGLIA_USCITA_REDDITI)
      return `Oltre ${e(SOGLIA_USCITA_IVA)}: IVA dalla fattura che supera la soglia; forfettario per i redditi nel ${anno}, regime ordinario dal ${dopo}.`;
    return `Oltre ${e(SOGLIA_USCITA_REDDITI)}: regime ordinario già dal ${anno}; IVA dalla fattura che supera ${e(SOGLIA_USCITA_IVA)}.`;
  }
  if (ricavi <= SOGLIA_USCITA_IVA)
    return anno === 2026
      ? `Oltre ${e(SOGLIA_FORFETTARIO)}: IVA in fattura dal 2027; per le imposte sui redditi resti nel forfettario anche nel 2027 (soglia ${e(SOGLIA_FORFETTARIO_REDDITI)}).`
      : `Oltre ${e(SOGLIA_FORFETTARIO)}: regime ordinario dal ${dopo}.`;
  return `Oltre ${e(SOGLIA_USCITA_IVA)}: fuori dal regime già dal ${anno}, con IVA dalla fattura che supera la soglia.`;
}

/** Soglia del forfettario di ODV e APS (art. 86 D.Lgs. 117/2017, modificato dal D.Lgs. 186/2025). */
export const SOGLIA_TERZO_SETTORE = 85_000;
/** Sotto questa soglia il bollo del trimestre può essere versato con il successivo. */
export const SOGLIA_BOLLO = 5_000;

const MESI = ["gen", "feb", "mar", "apr", "mag", "giu", "lug", "ago", "set", "ott", "nov", "dic"];

/** Integrazioni e autofatture in inversione contabile: IVA a debito e a credito. */
const INVERSIONE = new Set(["TD16", "TD17", "TD18", "TD19", "TD22"]);
/** Autofatture per splafonamento e autoconsumo: IVA solo a debito. */
const AUTOFATTURE = new Set(["TD21", "TD27"]);

const NATURE: Record<string, string> = {
  N1: "Escluse",
  N2: "Non soggette",
  N3: "Non imponibili",
  N4: "Esenti",
  N5: "Regime del margine",
  N6: "Inversione contabile",
  N7: "IVA assolta in altro Stato UE",
};

function vuote(): Somme {
  return { documenti: 0, imponibile: 0, imposta: 0, totale: 0, scissione: 0, differita: 0, ritenute: 0, contributi: 0 };
}

const num = (x: string | undefined) => Number(x) || 0;

/** Documento con importi già con segno (note di credito negative). */
interface Doc {
  v: Voce;
  segno: number;
  imponibile: number;
  imposta: number;
  totale: number;
  scissione: number;
  differita: number;
  ritenute: number;
  contributi: number;
  righe: RigaIva[];
}

function prepara(v: Voce): Doc {
  // Una nota di credito con importi positivi riduce i totali; se chi l'ha
  // emessa ha già messo importi negativi, il segno resta quello indicato.
  const base = num(v.imponibile) + num(v.imposta);
  const segno = v.nota_credito && base >= 0 ? -1 : 1;
  const righe = v.righe_iva ?? [];
  const perEsigibilita = (e: string) =>
    righe.filter((r) => r.esigibilita === e).reduce((a, r) => a + num(r.imposta), 0);
  // Indici delle versioni precedenti senza righe IVA: si usa il vecchio indicatore.
  const scissione = righe.length ? perEsigibilita("S") : v.scissione ? num(v.imposta) : 0;
  return {
    v,
    segno,
    imponibile: segno * num(v.imponibile),
    imposta: segno * num(v.imposta),
    totale: segno * num(v.totale),
    scissione: segno * scissione,
    differita: segno * perEsigibilita("D"),
    ritenute: segno * num(v.ritenute),
    contributi: segno * num(v.contributi_integrativi),
    righe,
  };
}

function aggiungi(s: Somme, d: Doc, conImponibile = true) {
  s.documenti += 1;
  if (conImponibile) s.imponibile += d.imponibile;
  s.imposta += d.imposta;
  s.totale += d.totale;
  s.scissione += d.scissione;
  s.differita += d.differita;
  s.ritenute += d.ritenute;
  s.contributi += d.contributi;
}

function aggiungiRighe(mappa: Map<string, RigaRiepilogo>, d: Doc) {
  for (const r of d.righe) {
    const natura = r.natura.trim().toUpperCase();
    const chiave = natura || `${Number(r.aliquota)}`;
    let riga = mappa.get(chiave);
    if (!riga) {
      const gruppo = NATURE[natura.split(".")[0]] ?? "";
      riga = {
        chiave,
        etichetta: natura ? `${natura}${gruppo ? ` · ${gruppo}` : ""}` : `IVA ${Number(r.aliquota).toLocaleString("it-IT")}%`,
        imponibile: 0,
        imposta: 0,
      };
      mappa.set(chiave, riga);
    }
    riga.imponibile += d.segno * num(r.imponibile);
    riga.imposta += d.segno * num(r.imposta);
  }
}

/** Aliquote dalla più alta, poi le nature in ordine di codice. */
function ordinaRighe(m: Map<string, RigaRiepilogo>): RigaRiepilogo[] {
  return [...m.values()].sort((a, b) => {
    const na = a.chiave.startsWith("N");
    const nb = b.chiave.startsWith("N");
    if (na !== nb) return na ? 1 : -1;
    return na ? a.chiave.localeCompare(b.chiave) : Number(b.chiave) - Number(a.chiave);
  });
}

const iso = (d: Date) =>
  `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;

/**
 * Scadenze ordinarie del bollo sulle fatture elettroniche: 31 maggio,
 * 30 settembre, 30 novembre e fine febbraio dell'anno dopo. Il primo
 * trimestre sotto i 5.000 euro si versa con il secondo; se anche primo e
 * secondo insieme restano sotto, entrambi si versano con il terzo.
 */
export function scadenzeBollo(anno: number, importi: number[]): string[] {
  const [b1, b2] = importi;
  const secondo = b1 + b2 < SOGLIA_BOLLO ? `${anno}-11-30` : `${anno}-09-30`;
  const primo = b1 < SOGLIA_BOLLO ? secondo : `${anno}-05-31`;
  return [primo, secondo, `${anno}-11-30`, iso(new Date(anno + 1, 2, 0))];
}

function riconosciRegime(codici: string[]): Regime {
  const conteggi = new Map<string, number>();
  for (const c of codici) if (c) conteggi.set(c, (conteggi.get(c) ?? 0) + 1);
  const totale = [...conteggi.values()].reduce((a, b) => a + b, 0);
  for (const [codice, regime] of [
    ["RF19", "forfettario"],
    ["RF21", "terzo-settore"],
    ["RF02", "minimi"],
    ["RF20", "franchigia"],
  ] as const) {
    if (totale > 0 && (conteggi.get(codice) ?? 0) * 2 > totale) return regime;
  }
  return "ordinario";
}

/** Chiave che identifica lo stesso documento letto da file diversi. */
function impronta(v: Voce): string | null {
  if (!v.numero || !v.data) return null;
  return [v.tipo_documento, v.cedente.chiave, v.numero.trim().toUpperCase(), v.data].join("|");
}

export function calcola(voci: Voce[], propri: Set<string>, anno: number | null): Statistiche {
  const esclusi = { duplicati: 0, valuta: 0, comunicazioni: 0 };
  const visti = new Set<string>();
  const docs: Doc[] = [];
  for (const v of voci) {
    const chiave = impronta(v);
    if (chiave) {
      if (visti.has(chiave)) {
        esclusi.duplicati += 1;
        continue;
      }
      visti.add(chiave);
    }
    if ((v.divisa || "EUR").toUpperCase() !== "EUR") {
      esclusi.valuta += 1;
      continue;
    }
    if (v.tipo_documento === "TD29") {
      esclusi.comunicazioni += 1;
      continue;
    }
    docs.push(prepara(v));
  }

  // Autofatture: emesse e ricevute dall'utente stesso, oppure TD21 e TD27.
  const autofattura = (v: Voce) =>
    (propri.has(v.cedente.chiave) && propri.has(v.cessionario.chiave)) ||
    (AUTOFATTURE.has(v.tipo_documento) && propri.has(v.cedente.chiave));

  const emesse = vuote();
  const ricevute = vuote();
  let inversione = 0;
  let autofatture = 0;
  const clienti = new Map<string, PerControparte>();
  const fornitori = new Map<string, PerControparte>();
  const aliquoteEmesse = new Map<string, RigaRiepilogo>();
  const aliquoteRicevute = new Map<string, RigaRiepilogo>();

  // Ultimi 12 mesi rispetto a oggi.
  const oggi = new Date();
  const inizio12 = iso(new Date(oggi.getFullYear() - 1, oggi.getMonth(), oggi.getDate() + 1));
  let ultimi12 = 0;
  const regimiPeriodo: string[] = [];
  const regimiTutti: string[] = [];
  for (const d of docs) {
    if (autofattura(d.v) || direzione(d.v, propri) !== "emessa") continue;
    regimiTutti.push(d.v.regime);
    if (anno === null || d.v.anno === anno) regimiPeriodo.push(d.v.regime);
    if (d.v.data >= inizio12) ultimi12 += d.imponibile;
  }
  const regime = riconosciRegime(regimiPeriodo.length ? regimiPeriodo : regimiTutti);

  const anni = [...new Set(docs.map((d) => d.v.anno).filter((a) => a > 0))].sort((a, b) => a - b);
  const etichette = anno === null ? anni.map(String) : MESI;
  const periodi = etichette.map((etichetta) => ({ etichetta, emesse: 0, ricevute: 0 }));
  const iva = etichette.map((etichetta) => ({ etichetta, debito: 0, credito: 0 }));
  const bolli = [0, 0, 0, 0];
  const bolliDoc = [0, 0, 0, 0];

  for (const d of docs) {
    const v = d.v;
    if (anno !== null && v.anno !== anno) continue;
    const indice = anno === null ? anni.indexOf(v.anno) : Number(v.data.slice(5, 7)) - 1;
    const p = periodi[indice];
    const pi = iva[indice];

    if (autofattura(v)) {
      autofatture += d.imposta;
      if (pi) pi.debito += d.imposta;
      continue;
    }
    const dir = direzione(v, propri);
    if (dir === "sconosciuta") continue;

    if (dir === "ricevuta" && INVERSIONE.has(v.tipo_documento)) {
      // L'IVA integrata va a debito e a credito; l'imponibile della TD16 è
      // già nella fattura del fornitore, quello delle altre è l'acquisto
      // estero che non passa dallo SdI.
      inversione += d.imposta;
      if (pi) {
        pi.debito += d.imposta;
        pi.credito += d.imposta;
      }
      if (v.tipo_documento === "TD16") continue;
      ricevute.documenti += 1;
      ricevute.imponibile += d.imponibile;
      ricevute.totale += d.imponibile;
      if (p) p.ricevute += d.imponibile;
      const altro = controparte(v, propri);
      let c = fornitori.get(altro.chiave || altro.nome);
      if (!c) {
        c = { chiave: altro.chiave, nome: altro.nome || altro.chiave, ...vuote() };
        fornitori.set(altro.chiave || altro.nome, c);
      }
      c.documenti += 1;
      c.imponibile += d.imponibile;
      c.totale += d.imponibile;
      continue;
    }

    const somme = dir === "emessa" ? emesse : ricevute;
    aggiungi(somme, d);
    aggiungiRighe(dir === "emessa" ? aliquoteEmesse : aliquoteRicevute, d);
    const altro = controparte(v, propri);
    const mappa = dir === "emessa" ? clienti : fornitori;
    let c = mappa.get(altro.chiave || altro.nome);
    if (!c) {
      c = { chiave: altro.chiave, nome: altro.nome || altro.chiave, ...vuote() };
      mappa.set(altro.chiave || altro.nome, c);
    }
    aggiungi(c, d);
    if (p) {
      if (dir === "emessa") p.emesse += d.imponibile;
      else p.ricevute += d.imponibile;
    }
    if (pi) {
      if (dir === "emessa") pi.debito += d.imposta - d.scissione;
      else pi.credito += d.imposta;
    }
    if (dir === "emessa" && anno !== null) {
      const b = num(v.bollo);
      if (b > 0) {
        const t = Math.floor((Number(v.data.slice(5, 7)) - 1) / 3);
        if (t >= 0 && t < 4) {
          bolli[t] += b;
          bolliDoc[t] += 1;
        }
      }
    }
  }

  const scadenze = anno !== null ? scadenzeBollo(anno, bolli) : [];
  const bollo =
    anno !== null && bolliDoc.some((n) => n > 0)
      ? bolli.map((importo, i) => ({ trimestre: i + 1, documenti: bolliDoc[i], importo, scadenza: scadenze[i] }))
      : [];

  const ordina = (m: Map<string, PerControparte>) => [...m.values()].sort((a, b) => b.imponibile - a.imponibile);
  return {
    emesse,
    ricevute,
    inversione,
    autofatture,
    periodi,
    iva,
    aliquoteEmesse: ordinaRighe(aliquoteEmesse),
    aliquoteRicevute: ordinaRighe(aliquoteRicevute),
    bollo,
    clienti: ordina(clienti),
    fornitori: ordina(fornitori),
    anni,
    regime,
    forfettario: regime !== "ordinario",
    ricavi: emesse.imponibile - emesse.contributi,
    ultimi12,
    inizio12,
    esclusi,
  };
}

/** Importo in euro senza simbolo, con due decimali. */
export function euro(n: number): string {
  // Evita "-0,00" per i residui di arrotondamento.
  const x = Math.abs(n) < 0.005 ? 0 : n;
  // Separatore delle migliaia anche a quattro cifre (1.234,00), come nei registri.
  const [intera, decimali] = Math.abs(x).toFixed(2).split(".");
  return `${x < 0 ? "-" : ""}${intera.replace(/\B(?=(\d{3})+(?!\d))/g, ".")},${decimali}`;
}

/** Importo abbreviato per gli assi (12,5k). */
export function breve(n: number): string {
  const a = Math.abs(n);
  if (a >= 1_000_000) return `${(n / 1_000_000).toLocaleString("it-IT", { maximumFractionDigits: 1 })} mln`;
  if (a >= 1000) return `${(n / 1000).toLocaleString("it-IT", { maximumFractionDigits: 1 })}k`;
  return n.toLocaleString("it-IT", { maximumFractionDigits: 0 });
}
