// Copyright (c) 2026 Andrea Re - info@digitare.net
// Autore: Andrea Re @ 2026 - info@digitare.net
//
// Tipi e chiamate verso il backend Rust.

import { invoke } from "@tauri-apps/api/core";

export interface SoggettoBreve {
  nome: string;
  chiave: string;
  comune: string;
}

export interface Voce {
  id: string;
  file: string;
  nome_file: string;
  corpo: number;
  corpi_nel_file: number;
  tipo_documento: string;
  descrizione_tipo: string;
  nota_credito: boolean;
  numero: string;
  data: string;
  anno: number;
  cedente: SoggettoBreve;
  cessionario: SoggettoBreve;
  totale: string;
  imponibile: string;
  imposta: string;
  scissione: boolean;
  /** Regime fiscale del cedente (RF19 = forfettario). */
  regime: string;
  /** Righe IVA per aliquota o natura (assenti negli indici delle versioni precedenti). */
  righe_iva?: RigaIva[];
  ritenute?: string;
  /** Imposta di bollo virtuale. */
  bollo?: string;
  /** Contributi integrativi delle casse professionali. */
  contributi_integrativi?: string;
  divisa: string;
  prima_scadenza: string;
  firmato: boolean;
  contenitore: string;
  allegati: number;
  avvisi: number;
  controlli: number;
  testo: string;
}

export interface RigaIva {
  aliquota: string;
  natura: string;
  imponibile: string;
  imposta: string;
  /** I immediata, D differita, S scissione dei pagamenti. */
  esigibilita: string;
}

export interface VoceMessaggio {
  file: string;
  sigla: string;
  descrizione: string;
  riferito_a: string;
  identificativo_sdi: string;
  data: string;
  esito: string;
  note: string;
  errori: { codice: string; descrizione: string; suggerimento: string }[];
}

export interface FileScartato {
  file: string;
  motivo: string;
}

export interface Esito {
  voci: Voce[];
  messaggi: VoceMessaggio[];
  scartati: FileScartato[];
  non_raggiungibili: string[];
}

export interface Impostazioni {
  cartelle: string[];
  file_singoli: string[];
  identificativi_propri: string[];
  contrassegnate: string[];
  lette: string[];
  benvenuto_visto: boolean;
  file_trascinati: "chiedi" | "copia" | "lascia";
  vista: "moderna" | "standard";
  zoom: number;
  aggiornamenti: boolean;
  /** Consenso a scaricare elenco AgID e liste di revoca (null: non ancora chiesto). */
  verifica_in_rete: boolean | null;
  aggiornamenti_chiesto: boolean;
}

export interface Novita {
  versione: string;
  gruppi: { titolo: string; voci: string[] }[];
}

export interface EsitoAggiornamenti {
  attuale: string;
  ultima: string;
  disponibile: boolean;
  /** Novità delle versioni successive a quella in uso, dalla più recente. */
  novita: Novita[];
}

export interface Avvio {
  impostazioni: Impostazioni;
  cartella_dati: string;
  portable: boolean;
  versione: string;
  primo_avvio: boolean;
  cartella_standard: string;
  cartella_portable: string;
  portable_possibile: boolean;
  /** microsoft-store, mac-app-store, flathub, snap, aur oppure diretta. */
  distribuzione: string;
  /** Installato da uno store: aggiornamenti e cartella dati li gestisce lo store. */
  da_store: boolean;
  /**
   * Aggiornamento dall'applicazione (pacchetti Linux scaricati da GitHub):
   * "automatico" per AppImage, "pacchetto" per .deb e .rpm (chiede la password),
   * vuoto se si scarica dalla pagina delle versioni.
   */
  aggiornamento_integrato: "automatico" | "pacchetto" | "";
}

export interface Allegato {
  nome: string | null;
  formato: string | null;
  descrizione: string | null;
  dimensione: number;
}

// Sottoinsieme del modello dati usato direttamente dall'interfaccia.
export interface Fattura {
  versione: string | null;
  corpi: { allegati: Allegato[] }[];
  avvisi: string[];
}

/** Esito di un controllo in rete sul certificato (certificatore o revoca). */
export interface ControlloFirma {
  esito: "valida" | "non_valida" | "non_verificabile";
  dettaglio: string;
}

/** Esito della verifica della firma del gestore su una PEC. */
export interface EsitoPec {
  esito: "valida" | "non_valida" | "non_verificabile";
  dettaglio: string;
  gestore: string;
  oggetto: string;
}

export interface Firmatario {
  livello: number;
  esito: "valida" | "non_valida" | "non_verificabile";
  dettaglio: string;
  nome: string;
  codice_fiscale: string;
  organizzazione: string;
  emittente: string;
  valido_dal: string;
  valido_al: string;
  data_firma: string;
  certificato_in_corso_di_validita: boolean;
  algoritmo: string;
  /** Certificatore accreditato AgID: presente solo dopo `verificaFirme`. */
  catena: ControlloFirma | null;
  /** Revoca del certificato: presente solo dopo `verificaFirme`. */
  revoca: ControlloFirma | null;
}

export interface Controllo {
  gravita: "errore" | "avviso";
  codice: string | null;
  messaggio: string;
  corpo: number | null;
}

export interface Dettaglio {
  html: string;
  xml: string;
  fattura: Fattura;
  firmato: boolean;
  livelli_firma: number;
  certificati: number;
  firme: Firmatario[];
  controlli: Controllo[];
}

export interface FoglioTabella {
  nome: string;
  righe: string[][];
  troncato: boolean;
}

export type AnteprimaAllegato =
  | { tipo: "immagine"; mime: string }
  | { tipo: "pdf" }
  | { tipo: "word" }
  | { tipo: "testo"; testo: string; formato: "testo" | "xml" | "json"; troncato: boolean }
  | { tipo: "html"; html: string }
  | { tipo: "tabella"; fogli: FoglioTabella[] }
  | { tipo: "archivio"; voci: { nome: string; dimensione: number }[] }
  | { tipo: "non_disponibile"; motivo: string };

export interface StatoFoglio {
  presente: boolean;
  aggiornato_il: string;
  percorso: string;
}

export const api = {
  avvio: () => invoke<Avvio>("avvio"),
  salvaImpostazioni: (impostazioni: Impostazioni) =>
    invoke<void>("salva_impostazioni", { impostazioni }),
  scansiona: (percorsi: string[]) => invoke<Esito>("scansiona", { percorsi }),
  dettaglio: (file: string, corpo: number) =>
    invoke<Dettaglio>("dettaglio", { file, corpo }),
  /** Verifica anche certificatore accreditato e revoca (usa Internet). */
  verificaFirme: (file: string, inRete: boolean) => invoke<Firmatario[]>("verifica_firme", { file, inRete }),
  /** Firma del gestore della PEC da cui proviene il documento (null se non è una PEC). */
  verificaPec: (file: string, inRete: boolean) => invoke<EsitoPec | null>("verifica_pec", { file, inRete }),
  /** Chiede dove salvare e salva; restituisce false se l'utente annulla. */
  salvaAllegato: (file: string, corpo: number, indice: number) =>
    invoke<boolean>("salva_allegato", { file, corpo, indice }),
  apriAllegato: (file: string, corpo: number, indice: number) =>
    invoke<void>("apri_allegato", { file, corpo, indice }),
  anteprimaAllegato: (file: string, corpo: number, indice: number, interno: string[]) =>
    invoke<AnteprimaAllegato>("anteprima_allegato", { file, corpo, indice, interno }),
  byteAllegato: (file: string, corpo: number, indice: number, interno: string[]) =>
    invoke<ArrayBuffer>("byte_allegato", { file, corpo, indice, interno }),
  preparaPdfFoglio: (file: string, corpo: number, html: string) =>
    invoke<void>("prepara_pdf_foglio", { file, corpo, html }),
  /** Finestra di stampa del sistema per la pagina indicata (solo macOS). */
  stampaPagina: (html: string) => invoke<void>("stampa_pagina", { html }),
  apriCartella: (percorso: string) => invoke<void>("apri_cartella", { percorso }),
  mostraNellaCartella: (file: string) => invoke<void>("mostra_nella_cartella", { file }),
  /** Cambia la cartella dati; se cambia davvero, l'applicazione si riavvia. */
  cambiaCartellaDati: (portable: boolean) => invoke<void>("cambia_cartella_dati", { portable }),
  apriSito: () => invoke<void>("apri_sito"),
  controllaAggiornamenti: () => invoke<EsitoAggiornamenti>("controlla_aggiornamenti"),
  apriDownload: () => invoke<void>("apri_download"),
  /** Installa l'ultima versione; restituisce quella installata o null se non ce n'è una nuova. */
  installaAggiornamento: () => invoke<string | null>("installa_aggiornamento"),
  apriStore: () => invoke<void>("apri_store"),
  riavvia: () => invoke<void>("riavvia"),
  scriviEmail: (oggetto: string, testo: string) => invoke<void>("scrivi_email", { oggetto, testo }),
  apriDonazione: (url: string) => invoke<void>("apri_donazione", { url }),
  copiaInArchivio: (percorsi: string[]) =>
    invoke<string[]>("copia_in_archivio", { percorsi }),
  cartellaArchivio: () => invoke<string>("cartella_archivio"),
  foglioStato: () => invoke<StatoFoglio>("foglio_stile_stato"),
  foglioAggiorna: () => invoke<StatoFoglio>("foglio_stile_aggiorna"),
  foglioImporta: (sorgente: string) =>
    invoke<StatoFoglio>("foglio_stile_importa", { sorgente }),
  foglioLeggi: () => invoke<string | null>("foglio_stile_leggi"),
  trasformaStandard: (xml: string) => invoke<string>("trasforma_standard", { xml }),
  /** Chiede dove salvare e salva; restituisce false se l'utente annulla. */
  salvaTesto: (nome: string, tipo: "csv" | "html" | "xml", testo: string) =>
    invoke<boolean>("salva_testo", { nome, tipo, testo }),
};
