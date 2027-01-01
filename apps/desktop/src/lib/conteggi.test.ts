// Copyright (c) 2026 Andrea Re - info@digitare.net
// Autore: Andrea Re @ 2026 - info@digitare.net
//
// Test dei conteggi di statistiche e rubrica: note di credito, doppioni,
// valute, TD29, inversione contabile, autofatture, bollo e soglie del
// regime forfettario. Si eseguono con `npm test`.

import { test } from "node:test";
import assert from "node:assert/strict";
import { calcola, esitoForfettario as ef, euro, scadenzeBollo } from "./statistiche";
import { rubrica, importoConSegno } from "./archivio";

test("statistiche e rubrica", () => {
  const IO = { nome: "Io", chiave: "IT01", comune: "" };
  const CLI = { nome: "Cliente", chiave: "IT02", comune: "" };
  const PA = { nome: "Comune", chiave: "IT03", comune: "" };
  const EST = { nome: "Fornitore UE", chiave: "DE99", comune: "" };
  let n = 0;
  function voce(o: any) {
    n++;
    const righe = o.righe ?? [{ aliquota: "22", natura: "", imponibile: o.imp, imposta: String(Number(o.imp) * 0.22), esigibilita: o.esig ?? "I" }];
    const imponibile = righe.reduce((a: number, r: any) => a + Number(r.imponibile), 0);
    const imposta = righe.reduce((a: number, r: any) => a + Number(r.imposta), 0);
    return { id: String(n), numero: o.numero ?? String(n), data: o.data ?? "2026-02-10", anno: Number((o.data ?? "2026").slice(0, 4)),
      tipo_documento: o.tipo ?? "TD01", nota_credito: ["TD04", "TD08"].includes(o.tipo), cedente: o.da ?? IO, cessionario: o.a ?? CLI,
      imponibile: String(imponibile), imposta: String(imposta), totale: String(imponibile + imposta), scissione: false, regime: o.regime ?? "RF01",
      divisa: o.divisa ?? "EUR", righe_iva: righe, ritenute: o.rit ?? "0", bollo: o.bollo ?? "0", contributi_integrativi: o.cassa ?? "0" } as any;
  }
  const propri = new Set(["IT01"]);
  const voci = [
    voce({ imp: "1000", rit: "200" }),
    voce({ imp: "1000", numero: "1" }), // duplicato della prima
    voce({ tipo: "TD04", imp: "100" }),
    voce({ imp: "500", a: PA, esig: "S" }),
    voce({ imp: "300", divisa: "USD" }),
    voce({ da: CLI, a: IO, imp: "400" }), // acquisto
    voce({ da: CLI, a: IO, righe: [{ aliquota: "0", natura: "N6.3", imponibile: "1000", imposta: "0", esigibilita: "" }] }),
    voce({ da: CLI, a: IO, tipo: "TD16", imp: "1000" }),
    voce({ da: EST, a: IO, tipo: "TD17", imp: "200" }),
    voce({ da: IO, a: IO, tipo: "TD27", imp: "50" }),
    voce({ da: CLI, a: IO, tipo: "TD29", imp: "10" }),
    voce({ imp: "0", righe: [{ aliquota: "0", natura: "N2.2", imponibile: "100", imposta: "0", esigibilita: "" }], bollo: "2", data: "2026-05-02" }),
  ];
  const s = calcola(voci, propri, 2026);
  const r2 = (x: number) => Math.round(x * 100) / 100;
  assert.deepEqual(s.esclusi, { duplicati: 1, valuta: 1, comunicazioni: 1 });
  assert.equal(r2(s.emesse.imponibile), 1000 - 100 + 500 + 100);
  assert.equal(r2(s.emesse.imposta), 220 - 22 + 110);
  assert.equal(r2(s.emesse.scissione), 110);
  assert.equal(r2(s.emesse.ritenute), 200);
  assert.equal(r2(s.ricevute.imponibile), 400 + 1000 + 200); // TD16 non conteggiata
  assert.equal(r2(s.ricevute.imposta), 88);
  assert.equal(r2(s.inversione), 220 + 44);
  assert.equal(r2(s.autofatture), 11);
  const saldo = s.emesse.imposta - s.emesse.scissione + s.autofatture - s.ricevute.imposta;
  const mesi = s.iva.reduce((a, p) => a + p.debito - p.credito, 0);
  assert.equal(r2(saldo), r2(mesi));
  assert.equal(s.regime, "ordinario");
  assert.equal(s.bollo[1].importo, 2);
  assert.equal(s.aliquoteEmesse[0].etichetta, "IVA 22%");
  assert.equal(s.aliquoteEmesse[1].etichetta, "N2.2 · Non soggette");
  assert.equal(s.fornitori.find((f) => f.chiave === "DE99")!.imponibile, 200);
  assert.deepEqual(scadenzeBollo(2027, [100, 100, 0, 0]), ["2027-11-30", "2027-11-30", "2027-11-30", "2028-02-29"]);
  assert.deepEqual(scadenzeBollo(2026, [6000, 0, 0, 0]), ["2026-05-31", "2026-09-30", "2026-11-30", "2027-02-28"]);
  assert.deepEqual(scadenzeBollo(2026, [3000, 3000, 0, 0])[0], "2026-09-30");
  const f = calcola([voce({ imp: "1000", regime: "RF21", righe: [{ aliquota: "0", natura: "N2.2", imponibile: "1040", imposta: "0", esigibilita: "" }], cassa: "40" })], propri, 2026);
  assert.equal(f.regime, "terzo-settore");
  assert.equal(f.ricavi, 1000);
  assert.equal(euro(7928.8), "7.928,80"); assert.equal(euro(-1234567.5), "-1.234.567,50"); assert.equal(euro(-0.001), "0,00"); assert.equal(euro(12), "12,00");
  assert.equal(ef(2027, 80000), "");
  assert.match(ef(2027, 90000), /IVA in fattura dal 2028/);
  assert.match(ef(2027, 110000), /regime ordinario dal 2028/);
  assert.match(ef(2027, 120000), /regime ordinario già dal 2027/);
  assert.match(ef(2026, 90000), /anche nel 2027/);
  assert.match(ef(2026, 105000), /già dal 2026/);
  assert.match(ef(2025, 90000), /regime ordinario dal 2026/);
  {
    const X = { nome: "Misto srl", chiave: "IT77", comune: "" };
    const vv = [
      voce({ a: X, imp: "1000", numero: "A1" }),
      voce({ a: X, imp: "1000", numero: "A1" }), // doppione
      voce({ a: X, tipo: "TD04", imp: "100" }),
      voce({ a: X, imp: "-50" }), // TD01 con importi negativi
      voce({ da: X, a: IO, imp: "400" }),
      voce({ da: X, a: IO, tipo: "TD16", imp: "400" }),
      voce({ da: X, a: IO, imp: "10", tipo: "TD29" }),
      voce({ da: X, a: IO, imp: "10", divisa: "USD" }),
    ];
    const [c] = rubrica(vv, propri);
    assert.equal(c.documenti, 8);
    assert.equal(r2(c.vendite.imponibile), 850);
    assert.equal(r2(c.vendite.totale), 1037);
    assert.equal(c.vendite.documenti, 3);
    assert.equal(r2(c.acquisti.imponibile), 400);
    assert.equal(r2(c.acquisti.totale), 488);
    assert.equal(importoConSegno(vv[2]), -122);
    assert.equal(importoConSegno(vv[3]), -61);
  }
});
