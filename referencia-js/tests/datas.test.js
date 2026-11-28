import test from "node:test";
import assert from "node:assert/strict";
import {
  ultimoDiaDoMes,
  somarMeses,
  dataFechamento,
  dataVencimento,
  mesDaFatura,
  mesFaturaAberta,
  validarData,
  validarMes,
} from "../www/core/index.js";

test("ultimoDiaDoMes considera bissexto", () => {
  assert.equal(ultimoDiaDoMes("2024-02"), 29);
  assert.equal(ultimoDiaDoMes("2025-02"), 28);
  assert.equal(ultimoDiaDoMes("2026-02"), 28);
  assert.equal(ultimoDiaDoMes("2024-04"), 30);
  assert.equal(ultimoDiaDoMes("2024-01"), 31);
  assert.equal(ultimoDiaDoMes("2000-02"), 29);
  assert.equal(ultimoDiaDoMes("1900-02"), 28);
});

test("somarMeses vira o ano, inclusive negativo", () => {
  assert.equal(somarMeses("2026-01", -1), "2025-12");
  assert.equal(somarMeses("2026-12", 1), "2027-01");
  assert.equal(somarMeses("2026-06", 12), "2027-06");
  assert.equal(somarMeses("2026-03", -15), "2024-12");
});

test("dataFechamento limita ao ultimo dia do mes", () => {
  const cartao = { diaFechamento: 31, diaVencimento: 10 };
  assert.equal(dataFechamento("2026-02", cartao), "2026-02-28");
  assert.equal(dataFechamento("2024-02", cartao), "2024-02-29");
  assert.equal(dataFechamento("2026-01", cartao), "2026-01-31");
});

test("dataVencimento: mesmo mes se diaVencimento > diaFechamento", () => {
  const cartao = { diaFechamento: 5, diaVencimento: 20 };
  assert.equal(dataVencimento("2026-03", cartao), "2026-03-20");
});

test("dataVencimento: mes seguinte se diaVencimento <= diaFechamento", () => {
  const cartao = { diaFechamento: 20, diaVencimento: 10 };
  assert.equal(dataVencimento("2026-01", cartao), "2026-02-10");
  assert.equal(dataVencimento("2026-12", cartao), "2027-01-10");
});

test("dataVencimento limita o dia ao ultimo do mes", () => {
  const cartao = { diaFechamento: 1, diaVencimento: 31 };
  assert.equal(dataVencimento("2026-04", cartao), "2026-04-30");
});

test("mesDaFatura: compra no dia do fechamento fica no mes", () => {
  const cartao = { diaFechamento: 10, diaVencimento: 20 };
  assert.equal(mesDaFatura("2026-03-10", cartao), "2026-03");
  assert.equal(mesDaFatura("2026-03-11", cartao), "2026-04");
  assert.equal(mesDaFatura("2026-03-09", cartao), "2026-03");
});

test("mesDaFatura com fechamento 31 em fevereiro", () => {
  const cartao = { diaFechamento: 31, diaVencimento: 10 };
  assert.equal(mesDaFatura("2026-02-28", cartao), "2026-02");
  assert.equal(mesDaFatura("2026-03-01", cartao), "2026-03");
  assert.equal(mesDaFatura("2024-02-29", cartao), "2024-02");
});

test("mesFaturaAberta equivale a mesDaFatura de hoje", () => {
  const cartao = { diaFechamento: 10, diaVencimento: 20 };
  assert.equal(mesFaturaAberta(cartao, "2026-06-08"), "2026-06");
  assert.equal(mesFaturaAberta(cartao, "2026-06-12"), "2026-07");
});

test("validarData e validarMes rejeitam datas e meses invalidos", () => {
  assert.throws(() => validarData("2026-02-30"), /data invalida/);
  assert.throws(() => validarData("2026-13-01"), /data invalida/);
  assert.throws(() => validarData("2026-1-1"), /data invalida/);
  assert.throws(() => validarMes("2026-13"), /mes invalido/);
  assert.throws(() => validarMes("2026-1"), /mes invalido/);
  assert.doesNotThrow(() => validarData("2024-02-29"));
});
