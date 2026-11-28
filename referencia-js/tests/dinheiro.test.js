import test from "node:test";
import assert from "node:assert/strict";
import { formatarBRL, lerBRL } from "../www/core/index.js";

test("formatarBRL formata positivos com ponto de milhar e virgula", () => {
  assert.equal(formatarBRL(123456), "R$ 1.234,56");
  assert.equal(formatarBRL(100), "R$ 1,00");
  assert.equal(formatarBRL(0), "R$ 0,00");
  assert.equal(formatarBRL(123456789), "R$ 1.234.567,89");
});

test("formatarBRL usa espaco comum e trata negativos", () => {
  assert.equal(formatarBRL(-100), "-R$ 1,00");
  assert.equal(formatarBRL(-123456), "-R$ 1.234,56");
  assert.ok(!formatarBRL(100).includes("\u00a0"));
});

test("formatarBRL rejeita valores nao inteiros", () => {
  assert.throws(() => formatarBRL(10.5), /inteiro/);
  assert.throws(() => formatarBRL("100"), /inteiro/);
});

test("lerBRL aceita os formatos do SPEC", () => {
  assert.equal(lerBRL("1.234,56"), 123456);
  assert.equal(lerBRL("1234,56"), 123456);
  assert.equal(lerBRL("12,5"), 1250);
  assert.equal(lerBRL("12"), 1200);
  assert.equal(lerBRL("R$ 12,00"), 1200);
  assert.equal(lerBRL("0"), 0);
  assert.equal(lerBRL("1.000"), 100000);
});

test("lerBRL rejeita entradas invalidas", () => {
  assert.throws(() => lerBRL(""), /vazio/);
  assert.throws(() => lerBRL("   "), /vazio/);
  assert.throws(() => lerBRL("-1,00"), /negativo/);
  assert.throws(() => lerBRL("abc"), /invalido/);
  assert.throws(() => lerBRL("12,345"), /invalido/);
  assert.throws(() => lerBRL(12), /invalido/);
  assert.throws(() => lerBRL("R$ "), /vazio/);
});
