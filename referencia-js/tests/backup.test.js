import test from "node:test";
import assert from "node:assert/strict";
import {
  estadoVazio,
  adicionarCartao,
  adicionarEntrada,
  adicionarGastoAVista,
  adicionarCompraCartao,
  pagarFatura,
  exportarBackup,
  importarBackup,
} from "../www/core/index.js";

function estadoCompleto() {
  let estado = estadoVazio(100000);
  estado = adicionarCartao(estado, {
    id: "c1",
    nome: "Cartao A",
    limite: 500000,
    diaFechamento: 10,
    diaVencimento: 20,
  });
  estado = adicionarEntrada(estado, {
    id: "e1",
    data: "2026-03-01",
    valor: 50000,
    descricao: "Salario",
  });
  estado = adicionarGastoAVista(estado, {
    id: "g1",
    data: "2026-03-02",
    valor: 20000,
    descricao: "Mercado",
  });
  estado = adicionarCompraCartao(estado, {
    id: "compra1",
    cartaoId: "c1",
    data: "2026-03-01",
    valorTotal: 30000,
    parcelas: 3,
    descricao: "Compra",
  });
  estado = pagarFatura(estado, {
    id: "p1",
    cartaoId: "c1",
    mesFatura: "2026-03",
    data: "2026-03-20",
    valor: 10000,
  });
  return estado;
}

test("exportarBackup gera JSON com versao 1 e estado", () => {
  const estado = estadoCompleto();
  const parsed = JSON.parse(exportarBackup(estado));
  assert.equal(parsed.versao, 1);
  assert.deepEqual(parsed.estado, estado);
});

test("backup ida e volta devolve estado igual", () => {
  const estado = estadoCompleto();
  const texto = exportarBackup(estado);
  const voltou = importarBackup(texto);
  assert.deepEqual(voltou, estado);
});

test("importarBackup rejeita JSON quebrado", () => {
  assert.throws(() => importarBackup("{nao json"), /JSON/);
  assert.throws(() => importarBackup(""), /JSON/);
});

test("importarBackup rejeita versao errada", () => {
  const estado = estadoCompleto();
  const texto = JSON.stringify({ versao: 2, estado });
  assert.throws(() => importarBackup(texto), /versao/);
  assert.throws(
    () => importarBackup(JSON.stringify({ estado })),
    /sem versao/
  );
});

test("importarBackup rejeita campo faltando ou estrutura invalida", () => {
  const estado = estadoCompleto();
  const semCampo = { ...estado };
  delete semCampo.entradas;
  assert.throws(
    () => importarBackup(JSON.stringify({ versao: 1, estado: semCampo })),
    /faltando/
  );

  assert.throws(
    () =>
      importarBackup(
        JSON.stringify({ versao: 1, estado: { ...estado, cartoes: "x" } })
      ),
    /lista/
  );
});

test("importarBackup rejeita data invalida no backup", () => {
  const estado = estadoCompleto();
  const quebrado = {
    ...estado,
    entradas: [{ ...estado.entradas[0], data: "2026-02-30" }],
  };
  assert.throws(
    () => importarBackup(JSON.stringify({ versao: 1, estado: quebrado })),
    /data invalida/
  );
});
