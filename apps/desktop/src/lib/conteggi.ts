// Copyright (c) 2026 Andrea Re - info@digitare.net
// Autore: Andrea Re @ 2026 - info@digitare.net
//
// Regole comuni per sommare i documenti, usate da statistiche e rubrica:
// segno delle note di credito, esclusione di doppioni, valute diverse
// dall'euro e comunicazioni TD29, trattamento delle integrazioni in
// inversione contabile.

import type { RigaIva, Voce } from "./api";

/** Integrazioni e autofatture in inversione contabile: IVA a debito e a credito. */
export const INVERSIONE = new Set(["TD16", "TD17", "TD18", "TD19", "TD22"]);
/** Autofatture per splafonamento e autoconsumo: IVA solo a debito. */
export const AUTOFATTURE = new Set(["TD21", "TD27"]);

export type MotivoEsclusione = "duplicato" | "valuta" | "comunicazione";

export const num = (x: string | undefined) => Number(x) || 0;

/** Documento con importi già con segno (note di credito negative). */
export interface Doc {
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

/**
 * Segno del documento nei totali: una nota di credito con importi positivi
 * li riduce; se chi l'ha emessa ha già messo importi negativi, o se una
 * fattura ha importi negativi, il segno resta quello indicato.
 */
export function segno(v: Voce): number {
  const base = num(v.imponibile) + num(v.imposta) || num(v.totale);
  return v.nota_credito && base >= 0 ? -1 : 1;
}

export function prepara(v: Voce): Doc {
  const fattore = segno(v);
  const righe = v.righe_iva ?? [];
  const perEsigibilita = (e: string) =>
    righe.filter((r) => r.esigibilita === e).reduce((a, r) => a + num(r.imposta), 0);
  // Indici delle versioni precedenti senza righe IVA: si usa il vecchio indicatore.
  const scissione = righe.length ? perEsigibilita("S") : v.scissione ? num(v.imposta) : 0;
  return {
    v,
    segno: fattore,
    imponibile: fattore * num(v.imponibile),
    imposta: fattore * num(v.imposta),
    totale: fattore * num(v.totale),
    scissione: fattore * scissione,
    differita: fattore * perEsigibilita("D"),
    ritenute: fattore * num(v.ritenute),
    contributi: fattore * num(v.contributi_integrativi),
    righe,
  };
}

/** Chiave che identifica lo stesso documento letto da file diversi (.xml e .p7m). */
function impronta(v: Voce): string | null {
  if (!v.numero || !v.data) return null;
  return [v.tipo_documento, v.cedente.chiave, v.numero.trim().toUpperCase(), v.data].join("|");
}

/** Motivo per cui un documento non entra nei totali, per ciascun id escluso. */
export function esclusioni(voci: Voce[]): Map<string, MotivoEsclusione> {
  const esclusi = new Map<string, MotivoEsclusione>();
  const visti = new Set<string>();
  for (const v of voci) {
    const chiave = impronta(v);
    if (chiave) {
      if (visti.has(chiave)) {
        esclusi.set(v.id, "duplicato");
        continue;
      }
      visti.add(chiave);
    }
    if ((v.divisa || "EUR").toUpperCase() !== "EUR") esclusi.set(v.id, "valuta");
    else if (v.tipo_documento === "TD29") esclusi.set(v.id, "comunicazione");
  }
  return esclusi;
}

/** Documenti da sommare, già con segno, e conteggio di quelli esclusi. */
export function documentiValidi(voci: Voce[]): {
  docs: Doc[];
  esclusi: { duplicati: number; valuta: number; comunicazioni: number };
} {
  const motivi = esclusioni(voci);
  const esclusi = { duplicati: 0, valuta: 0, comunicazioni: 0 };
  for (const m of motivi.values()) {
    if (m === "duplicato") esclusi.duplicati += 1;
    else if (m === "valuta") esclusi.valuta += 1;
    else esclusi.comunicazioni += 1;
  }
  return { docs: voci.filter((v) => !motivi.has(v.id)).map(prepara), esclusi };
}

/**
 * Importi verso la controparte: la TD16 non conta (è già nella fattura del
 * fornitore); le altre integrazioni valgono per l'imponibile, perché l'IVA
 * è versata da chi acquista e non dovuta al fornitore.
 */
export function importiControparte(d: Doc): { imponibile: number; imposta: number; totale: number } | null {
  const tipo = d.v.tipo_documento;
  if (tipo === "TD16") return null;
  if (INVERSIONE.has(tipo)) return { imponibile: d.imponibile, imposta: 0, totale: d.imponibile };
  return { imponibile: d.imponibile, imposta: d.imposta, totale: d.totale };
}
