import test from "node:test";
import assert from "node:assert/strict";
import {
  estadoVazio,
  definirSaldoInicial,
  adicionarCartao,
  editarCartao,
  removerCartao,
  adicionarEntrada,
  adicionarGastoAVista,
  adicionarCompraCartao,
  pagarFatura,
  editarLancamento,
  removerLancamento,
  totalDaFatura,
  restanteDaFatura,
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

test("estadoVazio e definirSaldoInicial", () => {
  const vazio = estadoVazio();
  assert.equal(vazio.saldoInicial, 0);
  assert.deepEqual(vazio.cartoes, []);
  const comSaldo = definirSaldoInicial(vazio, 12345);
  assert.equal(comSaldo.saldoInicial, 12345);
  assert.throws(() => estadoVazio(10.5), /inteiro/);
  assert.throws(() => definirSaldoInicial(vazio, "1"), /inteiro/);
});

test("validacoes de cartao", () => {
  let estado = estadoVazio();
  assert.throws(() => adicionarCartao(estado, cartao({ nome: "" })), /nome/);
  assert.throws(() => adicionarCartao(estado, cartao({ limite: -1 })), /limite/);
  assert.throws(
    () => adicionarCartao(estado, cartao({ diaFechamento: 0 })),
    /fechamento/
  );
  assert.throws(
    () => adicionarCartao(estado, cartao({ diaVencimento: 32 })),
    /vencimento/
  );
  estado = adicionarCartao(estado, cartao());
  assert.equal(estado.cartoes.length, 1);
});

test("editarCartao preserva id e aplica campos", () => {
  let estado = adicionarCartao(estadoVazio(), cartao());
  estado = editarCartao(estado, "c1", { nome: "Novo", diaFechamento: 15 });
  assert.equal(estado.cartoes[0].id, "c1");
  assert.equal(estado.cartoes[0].nome, "Novo");
  assert.equal(estado.cartoes[0].diaFechamento, 15);
  assert.equal(estado.cartoes[0].limite, 500000);
  assert.throws(() => editarCartao(estado, "x", { nome: "Z" }), /nao encontrado/);
});

test("remover cartao sem lancamentos ok; com compras e erro", () => {
  let estado = adicionarCartao(estadoVazio(), cartao());
  let removido = removerCartao(estado, "c1");
  assert.equal(removido.cartoes.length, 0);

  estado = adicionarCompraCartao(estado, {
    id: "compra1",
    cartaoId: "c1",
    data: "2026-03-01",
    valorTotal: 10000,
    parcelas: 1,
    descricao: "X",
  });
  assert.throws(() => removerCartao(estado, "c1"), /nao pode ser removido/);
});

test("remover cartao com pagamentos e erro", () => {
  let estado = estadoVazio(100000);
  estado = adicionarCartao(estado, cartao());
  estado = adicionarCompraCartao(estado, {
    id: "compra1",
    cartaoId: "c1",
    data: "2026-03-01",
    valorTotal: 10000,
    parcelas: 1,
    descricao: "X",
  });
  estado = pagarFatura(estado, {
    id: "p1",
    cartaoId: "c1",
    mesFatura: "2026-03",
    data: "2026-03-20",
  });
  estado = removerLancamento(estado, "compra", "compra1");
  assert.throws(() => removerCartao(estado, "c1"), /nao pode ser removido/);
});

test("adicionarCompraCartao valida cartao, parcelas e valor", () => {
  let estado = adicionarCartao(estadoVazio(), cartao());
  const base = {
    id: "compra1",
    cartaoId: "c1",
    data: "2026-03-01",
    valorTotal: 10000,
    parcelas: 1,
    descricao: "X",
  };
  assert.throws(
    () => adicionarCompraCartao(estado, { ...base, cartaoId: "zzz" }),
    /cartao nao encontrado/
  );
  assert.throws(
    () => adicionarCompraCartao(estado, { ...base, parcelas: 0 }),
    /parcelas/
  );
  assert.throws(
    () => adicionarCompraCartao(estado, { ...base, parcelas: 61 }),
    /parcelas/
  );
  assert.throws(
    () => adicionarCompraCartao(estado, { ...base, valorTotal: 0 }),
    /valor/
  );
  assert.throws(
    () => adicionarCompraCartao(estado, { ...base, data: "2026-02-30" }),
    /data invalida/
  );
  // Compra acima do limite é aceita.
  const grande = adicionarCompraCartao(estado, { ...base, valorTotal: 1000000 });
  assert.equal(grande.comprasCartao.length, 1);
});

test("id repetido e erro", () => {
  let estado = adicionarCartao(estadoVazio(), cartao());
  assert.throws(() => adicionarCartao(estado, cartao()), /id repetido/);
});

test("pagamento total, parcial, maior que restante e pagar duas vezes", () => {
  let estado = estadoVazio(1000000);
  estado = adicionarCartao(estado, cartao());
  estado = adicionarCompraCartao(estado, {
    id: "compra1",
    cartaoId: "c1",
    data: "2026-03-01",
    valorTotal: 30000,
    parcelas: 1,
    descricao: "X",
  });

  // Parcial
  let parcial = pagarFatura(estado, {
    id: "p1",
    cartaoId: "c1",
    mesFatura: "2026-03",
    data: "2026-03-15",
    valor: 10000,
  });
  assert.equal(restanteDaFatura(parcial, "c1", "2026-03"), 20000);

  // Maior que o restante
  assert.throws(
    () =>
      pagarFatura(parcial, {
        id: "p2",
        cartaoId: "c1",
        mesFatura: "2026-03",
        data: "2026-03-15",
        valor: 30000,
      }),
    /maior que o restante/
  );

  // Omitido paga o restante
  const total = pagarFatura(parcial, {
    id: "p2",
    cartaoId: "c1",
    mesFatura: "2026-03",
    data: "2026-03-15",
  });
  assert.equal(restanteDaFatura(total, "c1", "2026-03"), 0);

  // Pagar de novo é erro
  assert.throws(
    () =>
      pagarFatura(total, {
        id: "p3",
        cartaoId: "c1",
        mesFatura: "2026-03",
        data: "2026-03-15",
      }),
    /ja paga/
  );
});

test("pagar fatura vazia e erro", () => {
  let estado = estadoVazio(1000000);
  estado = adicionarCartao(estado, cartao());
  assert.throws(
    () =>
      pagarFatura(estado, {
        id: "p1",
        cartaoId: "c1",
        mesFatura: "2026-03",
        data: "2026-03-15",
      }),
    /fatura vazia/
  );
});

test("pagar tira da conta e nao conta duas vezes", () => {
  let estado = estadoVazio(100000);
  estado = adicionarCartao(estado, cartao());
  estado = adicionarCompraCartao(estado, {
    id: "compra1",
    cartaoId: "c1",
    data: "2026-03-01",
    valorTotal: 30000,
    parcelas: 1,
    descricao: "X",
  });

  let r = resumo(estado, "2026-03-05");
  assert.equal(r.naConta, 100000);
  assert.equal(r.faturasPendentesTotal, 30000);
  assert.equal(r.livre, 70000);

  estado = pagarFatura(estado, {
    id: "p1",
    cartaoId: "c1",
    mesFatura: "2026-03",
    data: "2026-03-20",
  });
  r = resumo(estado, "2026-03-20");
  assert.equal(r.naConta, 70000);
  assert.equal(r.faturasPendentesTotal, 0);
  assert.equal(r.livre, 70000);
});

test("editar valor ou parcelas da compra recalcula faturas e resumo", () => {
  let estado = adicionarCartao(estadoVazio(), cartao());
  estado = adicionarCompraCartao(estado, {
    id: "compra1",
    cartaoId: "c1",
    data: "2026-03-01",
    valorTotal: 30000,
    parcelas: 1,
    descricao: "X",
  });
  assert.equal(totalDaFatura(estado, "c1", "2026-03"), 30000);

  estado = editarLancamento(estado, "compra", "compra1", {
    valorTotal: 60000,
    parcelas: 3,
  });
  assert.equal(totalDaFatura(estado, "c1", "2026-03"), 20000);
  assert.equal(totalDaFatura(estado, "c1", "2026-04"), 20000);
  assert.equal(totalDaFatura(estado, "c1", "2026-05"), 20000);
  const r = resumo(estado, "2026-03-05");
  assert.equal(r.cartoes[0].limiteUsado, 60000);
});

test("editar compra nao pode deixar fatura paga acima do novo total", () => {
  let estado = estadoVazio(1000000);
  estado = adicionarCartao(estado, cartao());
  estado = adicionarCompraCartao(estado, {
    id: "compra1",
    cartaoId: "c1",
    data: "2026-03-01",
    valorTotal: 30000,
    parcelas: 1,
    descricao: "X",
  });
  estado = pagarFatura(estado, {
    id: "p1",
    cartaoId: "c1",
    mesFatura: "2026-03",
    data: "2026-03-20",
    valor: 30000,
  });

  // Reduzir o total abaixo do já pago deve ser rejeitado.
  assert.throws(
    () =>
      editarLancamento(estado, "compra", "compra1", { valorTotal: 10000 }),
    /acima do total/
  );

  // Aumentar o total continua permitido.
  estado = editarLancamento(estado, "compra", "compra1", {
    valorTotal: 40000,
  });
  assert.equal(totalDaFatura(estado, "c1", "2026-03"), 40000);
  assert.equal(restanteDaFatura(estado, "c1", "2026-03"), 10000);
});

test("editar lancamento de id inexistente e erro", () => {
  const estado = estadoVazio();
  assert.throws(
    () => editarLancamento(estado, "entrada", "x", { valor: 10 }),
    /nao encontrado/
  );
});

test("editar e remover entrada e gasto a vista", () => {
  let estado = estadoVazio();
  estado = adicionarEntrada(estado, {
    id: "e1",
    data: "2026-03-01",
    valor: 10000,
    descricao: "Sal",
  });
  estado = adicionarGastoAVista(estado, {
    id: "g1",
    data: "2026-03-02",
    valor: 5000,
    descricao: "Merc",
  });

  estado = editarLancamento(estado, "entrada", "e1", { valor: 20000 });
  assert.equal(estado.entradas[0].valor, 20000);
  estado = editarLancamento(estado, "aVista", "g1", { descricao: "Feira" });
  assert.equal(estado.gastosAVista[0].descricao, "Feira");

  estado = removerLancamento(estado, "entrada", "e1");
  assert.equal(estado.entradas.length, 0);
  estado = removerLancamento(estado, "aVista", "g1");
  assert.equal(estado.gastosAVista.length, 0);
});

test("editar pagamento respeitando o restante", () => {
  let estado = estadoVazio(1000000);
  estado = adicionarCartao(estado, cartao());
  estado = adicionarCompraCartao(estado, {
    id: "compra1",
    cartaoId: "c1",
    data: "2026-03-01",
    valorTotal: 30000,
    parcelas: 1,
    descricao: "X",
  });
  estado = pagarFatura(estado, {
    id: "p1",
    cartaoId: "c1",
    mesFatura: "2026-03",
    data: "2026-03-20",
    valor: 10000,
  });

  estado = editarLancamento(estado, "pagamento", "p1", { valor: 30000 });
  assert.equal(restanteDaFatura(estado, "c1", "2026-03"), 0);

  // outro pagamento não pode passar do total
  assert.throws(
    () =>
      editarLancamento(estado, "pagamento", "p1", { valor: 30001 }),
    /maior que o restante/
  );
});

test("tipo de lancamento invalido e erro", () => {
  const estado = estadoVazio();
  assert.throws(
    () => editarLancamento(estado, "xxx", "id", {}),
    /tipo de lancamento invalido/
  );
});

test("imutabilidade: estado de entrada nao muda", () => {
  const inicial = adicionarCartao(estadoVazio(100000), cartao());
  const foto = JSON.stringify(inicial);

  adicionarEntrada(inicial, {
    id: "e1",
    data: "2026-03-01",
    valor: 10000,
    descricao: "Sal",
  });
  adicionarGastoAVista(inicial, {
    id: "g1",
    data: "2026-03-01",
    valor: 5000,
    descricao: "G",
  });
  adicionarCompraCartao(inicial, {
    id: "compra1",
    cartaoId: "c1",
    data: "2026-03-01",
    valorTotal: 10000,
    parcelas: 2,
    descricao: "C",
  });
  editarCartao(inicial, "c1", { nome: "Mudou" });
  removerCartao(inicial, "c1");
  resumo(inicial, "2026-03-05");

  assert.equal(JSON.stringify(inicial), foto);
});
