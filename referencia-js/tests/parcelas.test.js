import test from "node:test";
import assert from "node:assert/strict";
import { dividirParcelas } from "../www/core/index.js";

test("dividirParcelas com resto distribui 1 centavo nas primeiras", () => {
  assert.deepEqual(dividirParcelas(10000, 3), [3334, 3333, 3333]);
  assert.deepEqual(dividirParcelas(100, 3), [34, 33, 33]);
});

test("dividirParcelas sem resto divide igual", () => {
  assert.deepEqual(dividirParcelas(900, 3), [300, 300, 300]);
  assert.deepEqual(dividirParcelas(10000, 1), [10000]);
});

test("dividirParcelas sempre soma o total", () => {
  for (const total of [1, 7, 999, 12345]) {
    for (const n of [1, 2, 3, 7, 12]) {
      const partes = dividirParcelas(total, n);
      assert.equal(partes.length, n);
      assert.equal(
        partes.reduce((a, b) => a + b, 0),
        total
      );
      assert.ok(partes.every(Number.isInteger));
    }
  }
});

test("dividirParcelas rejeita entradas invalidas", () => {
  assert.throws(() => dividirParcelas(100, 0), /parcelas/);
  assert.throws(() => dividirParcelas(100, -1), /parcelas/);
  assert.throws(() => dividirParcelas(100, 1.5), /parcelas/);
  assert.throws(() => dividirParcelas(-100, 2), /total/);
  assert.throws(() => dividirParcelas(10.5, 2), /total/);
});
