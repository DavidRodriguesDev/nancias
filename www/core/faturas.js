// Faturas e situacao de compras, sempre derivadas dos lancamentos.

import { dataFechamento, dataVencimento, mesDaFatura, somarMeses, validarMes } from "./datas.js";
import { acharCartao } from "./comum.js";
import { dividirParcelas } from "./parcelas.js";

export function diferencaEmMeses(de, para) {
  const a = validarMes(de);
  const b = validarMes(para);
  return (b.ano - a.ano) * 12 + (b.mes - a.mes);
}

function comprasDoCartao(estado, cartaoId) {
  return estado.comprasCartao.filter((compra) => compra.cartaoId === cartaoId);
}

function pagamentosDoCartao(estado, cartaoId) {
  return estado.pagamentosFatura.filter((pagamento) => pagamento.cartaoId === cartaoId);
}

export function mesesComMovimento(estado, cartaoId) {
  const cartao = acharCartao(estado, cartaoId);
  const meses = new Set();
  for (const compra of comprasDoCartao(estado, cartaoId)) {
    const inicio = mesDaFatura(compra.data, cartao);
    for (let k = 0; k < compra.parcelas; k += 1) {
      meses.add(somarMeses(inicio, k));
    }
  }
  for (const pagamento of pagamentosDoCartao(estado, cartaoId)) {
    meses.add(pagamento.mesFatura);
  }
  return [...meses].sort();
}

export function itensDaFatura(estado, cartaoId, mesFatura) {
  validarMes(mesFatura);
  const cartao = acharCartao(estado, cartaoId);
  const itens = [];
  for (const compra of comprasDoCartao(estado, cartaoId)) {
    const inicio = mesDaFatura(compra.data, cartao);
    const indice = diferencaEmMeses(inicio, mesFatura);
    if (indice < 0 || indice >= compra.parcelas) {
      continue;
    }
    const valores = dividirParcelas(compra.valorTotal, compra.parcelas);
    itens.push({
      compraId: compra.id,
      descricao: compra.descricao,
      data: compra.data,
      parcela: indice + 1,
      totalParcelas: compra.parcelas,
      valor: valores[indice],
    });
  }
  itens.sort((a, b) => {
    if (a.data !== b.data) {
      return a.data < b.data ? -1 : 1;
    }
    return a.compraId < b.compraId ? -1 : a.compraId > b.compraId ? 1 : 0;
  });
  return itens;
}

export function totalDaFatura(estado, cartaoId, mesFatura) {
  return itensDaFatura(estado, cartaoId, mesFatura).reduce(
    (soma, item) => soma + item.valor,
    0
  );
}

function somaPagamentos(estado, cartaoId, mesFatura, idExcluido) {
  return pagamentosDoCartao(estado, cartaoId)
    .filter(
      (pagamento) =>
        pagamento.mesFatura === mesFatura && pagamento.id !== idExcluido
    )
    .reduce((soma, pagamento) => soma + pagamento.valor, 0);
}

export function pagoDaFatura(estado, cartaoId, mesFatura) {
  validarMes(mesFatura);
  acharCartao(estado, cartaoId);
  return somaPagamentos(estado, cartaoId, mesFatura, undefined);
}

export function pagoDaFaturaExcluindo(estado, cartaoId, mesFatura, idExcluido) {
  validarMes(mesFatura);
  acharCartao(estado, cartaoId);
  return somaPagamentos(estado, cartaoId, mesFatura, idExcluido);
}

export function restanteDaFatura(estado, cartaoId, mesFatura) {
  return totalDaFatura(estado, cartaoId, mesFatura) - pagoDaFatura(estado, cartaoId, mesFatura);
}

export function statusDaFatura(estado, cartaoId, mesFatura, hoje) {
  const cartao = acharCartao(estado, cartaoId);
  const total = totalDaFatura(estado, cartaoId, mesFatura);
  if (total === 0) {
    return "vazia";
  }
  const restante = total - pagoDaFatura(estado, cartaoId, mesFatura);
  if (restante === 0) {
    return "paga";
  }
  if (hoje > dataFechamento(mesFatura, cartao)) {
    return "fechada";
  }
  return "aberta";
}

export function faturasPendentes(estado, cartaoId, hoje) {
  const cartao = acharCartao(estado, cartaoId);
  const mesAberta = mesDaFatura(hoje, cartao);
  return mesesComMovimento(estado, cartaoId).filter(
    (mes) => mes <= mesAberta && restanteDaFatura(estado, cartaoId, mes) > 0
  );
}

export function situacaoDaCompra(estado, compraId) {
  const compra = estado.comprasCartao.find((item) => item.id === compraId);
  if (!compra) {
    throw new Error("compra nao encontrada");
  }
  const cartao = acharCartao(estado, compra.cartaoId);
  const inicio = mesDaFatura(compra.data, cartao);
  const valores = dividirParcelas(compra.valorTotal, compra.parcelas);
  let faltam = 0;
  let valorRestante = 0;
  for (let k = 0; k < compra.parcelas; k += 1) {
    const mes = somarMeses(inicio, k);
    if (restanteDaFatura(estado, compra.cartaoId, mes) > 0) {
      faltam += 1;
      valorRestante += valores[k];
    }
  }
  const parcelaAtual = faltam === 0 ? compra.parcelas : compra.parcelas - faltam + 1;
  return {
    totalParcelas: compra.parcelas,
    parcelaAtual,
    faltam,
    valorRestante,
  };
}
