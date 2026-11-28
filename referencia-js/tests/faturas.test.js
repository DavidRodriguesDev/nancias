import test from "node:test";
import assert from "node:assert/strict";
import {
  estadoVazio,
  adicionarCartao,
  adicionarEntrada,
  adicionarGastoAVista,
  adicionarCompraCartao,
  pagarFatura,
  itensDaFatura,
  totalDaFatura,
  pagoDaFatura,
  restanteDaFatura,
  statusDaFatura,
  faturasPendentes,
  situacaoDaCompra,
  resumo,
} from "../www/core/index.js";

function cartao(over = {}) {
  return {
    id: "c1",
    nome: "Cartao A",
    limite: 500000,
    diaFechamento: 10,
    diaVencimento: 20,
    ...over,
  };
}

test("parcelas atravessam a virada do ano (novembro em 4x)", () => {
  let estado = estadoVazio();
  estado = adicionarCartao(estado, cartao());
  estado = adicionarCompraCartao(estado, {
    id: "compra1",
    cartaoId: "c1",
    data: "2026-11-15",
    valorTotal: 40000,
    parcelas: 4,
    descricao: "Compra",
  });

  assert.equal(totalDaFatura(estado, "c1", "2026-12"), 10000);
  assert.equal(totalDaFatura(estado, "c1", "2027-01"), 10000);
  assert.equal(totalDaFatura(estado, "c1", "2027-02"), 10000);
  // novembro 15 > fechamento 10 => primeira fatura e dezembro
  assert.equal(totalDaFatura(estado, "c1", "2026-11"), 0);
});

test("itensDaFatura traz dados e ordena por data e id", () => {
  let estado = estadoVazio();
  estado = adicionarCartao(estado, cartao());
  estado = adicionarCompraCartao(estado, {
    id: "b",
    cartaoId: "c1",
    data: "2026-03-01",
    valorTotal: 1000,
    parcelas: 1,
    descricao: "Segunda",
  });
  estado = adicionarCompraCartao(estado, {
    id: "a",
    cartaoId: "c1",
    data: "2026-03-01",
    valorTotal: 2000,
    parcelas: 1,
    descricao: "Primeira",
  });
  estado = adicionarCompraCartao(estado, {
    id: "c",
    cartaoId: "c1",
    data: "2026-02-05",
    valorTotal: 500,
    parcelas: 1,
    descricao: "Antiga",
  });

  const itens = itensDaFatura(estado, "c1", "2026-03");
  assert.deepEqual(
    itens.map((i) => i.compraId),
    ["a", "b"]
  );
  const item = itens.find((i) => i.compraId === "a");
  assert.equal(item.descricao, "Primeira");
  assert.equal(item.data, "2026-03-01");
  assert.equal(item.parcela, 1);
  assert.equal(item.totalParcelas, 1);
  assert.equal(item.valor, 2000);
});

test("total, pago e restante da fatura", () => {
  let estado = estadoVazio(100000);
  estado = adicionarCartao(estado, cartao());
  estado = adicionarCompraCartao(estado, {
    id: "compra1",
    cartaoId: "c1",
    data: "2026-03-01",
    valorTotal: 30000,
    parcelas: 1,
    descricao: "Compra",
  });
  estado = pagarFatura(estado, {
    id: "pag1",
    cartaoId: "c1",
    mesFatura: "2026-03",
    data: "2026-03-20",
    valor: 10000,
  });

  assert.equal(totalDaFatura(estado, "c1", "2026-03"), 30000);
  assert.equal(pagoDaFatura(estado, "c1", "2026-03"), 10000);
  assert.equal(restanteDaFatura(estado, "c1", "2026-03"), 20000);
});

test("statusDaFatura: vazia, paga, fechada e aberta", () => {
  let estado = estadoVazio(100000);
  estado = adicionarCartao(estado, cartao());

  assert.equal(statusDaFatura(estado, "c1", "2026-03", "2026-03-15"), "vazia");

  estado = adicionarCompraCartao(estado, {
    id: "compra1",
    cartaoId: "c1",
    data: "2026-03-01",
    valorTotal: 30000,
    parcelas: 1,
    descricao: "Compra",
  });

  assert.equal(statusDaFatura(estado, "c1", "2026-03", "2026-03-05"), "aberta");
  assert.equal(statusDaFatura(estado, "c1", "2026-03", "2026-03-11"), "fechada");

  estado = pagarFatura(estado, {
    id: "pag1",
    cartaoId: "c1",
    mesFatura: "2026-03",
    data: "2026-03-20",
  });
  assert.equal(statusDaFatura(estado, "c1", "2026-03", "2026-03-20"), "paga");
});

test("virada do mes: 600 em 3x, dia 5, fechamento 10", () => {
  let estado = estadoVazio();
  estado = adicionarCartao(estado, cartao());
  estado = adicionarCompraCartao(estado, {
    id: "compra1",
    cartaoId: "c1",
    data: "2026-03-05",
    valorTotal: 60000,
    parcelas: 3,
    descricao: "Compra",
  });

  // Hoje dia 8: apenas a fatura 1 (março) pendente.
  assert.deepEqual(faturasPendentes(estado, "c1", "2026-03-08"), ["2026-03"]);

  // Hoje dia 12: fatura 1 fechada e fatura 2 (abril) já aberta.
  assert.deepEqual(faturasPendentes(estado, "c1", "2026-03-12"), [
    "2026-03",
    "2026-04",
  ]);

  // A terceira parcela (maio) é comprometido futuro, não pendente.
  const r = resumo(estado, "2026-03-12");
  const card = r.cartoes[0];
  assert.equal(card.pendenteTotal, 40000);
  assert.equal(card.comprometidoFuturo, 20000);
  assert.equal(totalDaFatura(estado, "c1", "2026-04"), 20000);
  assert.equal(totalDaFatura(estado, "c1", "2026-05"), 20000);
});

test("faturasPendentes nao inclui meses futuros nem faturas pagas", () => {
  let estado = estadoVazio(1000000);
  estado = adicionarCartao(estado, cartao());
  estado = adicionarCompraCartao(estado, {
    id: "compra1",
    cartaoId: "c1",
    data: "2026-01-05",
    valorTotal: 30000,
    parcelas: 3,
    descricao: "Compra",
  });
  estado = pagarFatura(estado, {
    id: "pag1",
    cartaoId: "c1",
    mesFatura: "2026-01",
    data: "2026-01-10",
  });

  assert.deepEqual(faturasPendentes(estado, "c1", "2026-01-15"), ["2026-02"]);
});

test("exemplo da ideia central: 1500 - 200 - 100 = 1200", () => {
  let estado = estadoVazio(150000);
  estado = adicionarCartao(estado, cartao({ id: "cA", nome: "A" }));
  estado = adicionarCartao(
    estado,
    cartao({ id: "cB", nome: "B", diaFechamento: 20 })
  );
  estado = adicionarCompraCartao(estado, {
    id: "ca",
    cartaoId: "cA",
    data: "2026-03-01",
    valorTotal: 20000,
    parcelas: 1,
    descricao: "A",
  });
  estado = adicionarCompraCartao(estado, {
    id: "cb",
    cartaoId: "cB",
    data: "2026-03-01",
    valorTotal: 10000,
    parcelas: 1,
    descricao: "B",
  });

  const r = resumo(estado, "2026-03-01");
  assert.equal(r.naConta, 150000);
  assert.equal(r.faturasPendentesTotal, 30000);
  assert.equal(r.livre, 120000);
});

test("resumo considera entradas, gastos a vista e pagamentos na conta", () => {
  let estado = estadoVazio(100000);
  estado = adicionarCartao(estado, cartao());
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
    parcelas: 1,
    descricao: "Compra",
  });
  estado = pagarFatura(estado, {
    id: "pag1",
    cartaoId: "c1",
    mesFatura: "2026-03",
    data: "2026-03-20",
    valor: 10000,
  });

  const r = resumo(estado, "2026-03-20");
  // 100000 + 50000 - 20000 - 10000 = 120000
  assert.equal(r.naConta, 120000);
  assert.equal(r.faturasPendentesTotal, 20000);
  assert.equal(r.livre, 100000);
  // limite usado = restante da única fatura
  assert.equal(r.cartoes[0].limiteUsado, 20000);
  assert.equal(r.cartoes[0].limiteDisponivel, 480000);
});

test("resumo expoe pendentes com status e vencimento", () => {
  let estado = estadoVazio();
  estado = adicionarCartao(estado, cartao());
  estado = adicionarCompraCartao(estado, {
    id: "compra1",
    cartaoId: "c1",
    data: "2026-03-05",
    valorTotal: 10000,
    parcelas: 1,
    descricao: "Compra",
  });

  const r = resumo(estado, "2026-03-12");
  const pendente = r.cartoes[0].pendentes[0];
  assert.equal(pendente.mesFatura, "2026-03");
  assert.equal(pendente.total, 10000);
  assert.equal(pendente.restante, 10000);
  assert.equal(pendente.status, "fechada");
  assert.equal(pendente.vencimento, "2026-03-20");
});

test("situacaoDaCompra antes, durante e depois de pagar (3/10, faltam 8)", () => {
  let estado = estadoVazio(1000000);
  estado = adicionarCartao(estado, cartao());
  estado = adicionarCompraCartao(estado, {
    id: "compra1",
    cartaoId: "c1",
    data: "2026-01-05",
    valorTotal: 100000,
    parcelas: 10,
    descricao: "Compra",
  });

  let s = situacaoDaCompra(estado, "compra1");
  assert.deepEqual(s, {
    totalParcelas: 10,
    parcelaAtual: 1,
    faltam: 10,
    valorRestante: 100000,
  });

  estado = pagarFatura(estado, {
    id: "p1",
    cartaoId: "c1",
    mesFatura: "2026-01",
    data: "2026-01-10",
  });
  estado = pagarFatura(estado, {
    id: "p2",
    cartaoId: "c1",
    mesFatura: "2026-02",
    data: "2026-02-10",
  });

  s = situacaoDaCompra(estado, "compra1");
  assert.equal(s.totalParcelas, 10);
  assert.equal(s.faltam, 8);
  assert.equal(s.parcelaAtual, 3);
  assert.equal(s.valorRestante, 80000);
});

test("situacaoDaCompra totalmente paga (faltam 0 => parcelaAtual = total)", () => {
  let estado = estadoVazio(1000000);
  estado = adicionarCartao(estado, cartao());
  estado = adicionarCompraCartao(estado, {
    id: "compra1",
    cartaoId: "c1",
    data: "2026-01-05",
    valorTotal: 20000,
    parcelas: 2,
    descricao: "Compra",
  });
  estado = pagarFatura(estado, {
    id: "p1",
    cartaoId: "c1",
    mesFatura: "2026-01",
    data: "2026-01-10",
  });
  estado = pagarFatura(estado, {
    id: "p2",
    cartaoId: "c1",
    mesFatura: "2026-02",
    data: "2026-02-10",
  });

  const s = situacaoDaCompra(estado, "compra1");
  assert.equal(s.faltam, 0);
  assert.equal(s.parcelaAtual, 2);
  assert.equal(s.valorRestante, 0);
});

test("situacaoDaCompra de id inexistente e erro", () => {
  const estado = estadoVazio();
  assert.throws(() => situacaoDaCompra(estado, "nada"), /nao encontrada/);
});
