// Operacoes puras: recebem estado e devolvem um novo estado.

import { validarData, validarMes } from "./datas.js";
import {
  exigirDescricao,
  exigirId,
  exigirIdUnico,
  exigirInteiro,
  exigirValorPositivo,
} from "./comum.js";
import {
  pagoDaFatura,
  pagoDaFaturaExcluindo,
  restanteDaFatura,
  totalDaFatura,
} from "./faturas.js";

export function estadoVazio(saldoInicial = 0) {
  exigirInteiro(saldoInicial, "saldo inicial");
  return {
    saldoInicial,
    cartoes: [],
    entradas: [],
    gastosAVista: [],
    comprasCartao: [],
    pagamentosFatura: [],
  };
}

export function definirSaldoInicial(estado, valor) {
  exigirInteiro(valor, "saldo inicial");
  return { ...estado, saldoInicial: valor };
}

function validarCartao(campos) {
  const nome = typeof campos.nome === "string" ? campos.nome.trim() : "";
  if (nome === "") {
    throw new Error("nome do cartao nao pode ser vazio");
  }
  const limite = exigirInteiro(campos.limite, "limite", { min: 0 });
  const diaFechamento = exigirInteiro(campos.diaFechamento, "dia de fechamento", {
    min: 1,
    max: 31,
  });
  const diaVencimento = exigirInteiro(campos.diaVencimento, "dia de vencimento", {
    min: 1,
    max: 31,
  });
  return { nome, limite, diaFechamento, diaVencimento };
}

export function adicionarCartao(estado, campos) {
  const id = exigirIdUnico(estado, exigirId(campos.id));
  const dados = validarCartao(campos);
  return { ...estado, cartoes: [...estado.cartoes, { id, ...dados }] };
}

export function editarCartao(estado, id, campos) {
  exigirId(id);
  const atual = estado.cartoes.find((cartao) => cartao.id === id);
  if (!atual) {
    throw new Error("cartao nao encontrado");
  }
  const dados = validarCartao({ ...atual, ...campos });
  return {
    ...estado,
    cartoes: estado.cartoes.map((cartao) =>
      cartao.id === id ? { id, ...dados } : cartao
    ),
  };
}

export function removerCartao(estado, id) {
  exigirId(id);
  if (!estado.cartoes.some((cartao) => cartao.id === id)) {
    throw new Error("cartao nao encontrado");
  }
  const temCompras = estado.comprasCartao.some((compra) => compra.cartaoId === id);
  const temPagamentos = estado.pagamentosFatura.some(
    (pagamento) => pagamento.cartaoId === id
  );
  if (temCompras || temPagamentos) {
    throw new Error("cartao possui lancamentos e nao pode ser removido");
  }
  return {
    ...estado,
    cartoes: estado.cartoes.filter((cartao) => cartao.id !== id),
  };
}

function validarLancamento(campos) {
  validarData(campos.data);
  exigirValorPositivo(campos.valor);
  return { data: campos.data, valor: campos.valor, descricao: exigirDescricao(campos.descricao) };
}

export function adicionarEntrada(estado, campos) {
  const id = exigirIdUnico(estado, exigirId(campos.id));
  const dados = validarLancamento(campos);
  return { ...estado, entradas: [...estado.entradas, { id, ...dados }] };
}

export function adicionarGastoAVista(estado, campos) {
  const id = exigirIdUnico(estado, exigirId(campos.id));
  const dados = validarLancamento(campos);
  return { ...estado, gastosAVista: [...estado.gastosAVista, { id, ...dados }] };
}

export function adicionarCompraCartao(estado, campos) {
  const id = exigirIdUnico(estado, exigirId(campos.id));
  exigirId(campos.cartaoId);
  if (!estado.cartoes.some((cartao) => cartao.id === campos.cartaoId)) {
    throw new Error("cartao nao encontrado");
  }
  validarData(campos.data);
  exigirValorPositivo(campos.valorTotal);
  const parcelas = exigirInteiro(campos.parcelas, "parcelas", { min: 1, max: 60 });
  const compra = {
    id,
    cartaoId: campos.cartaoId,
    data: campos.data,
    valorTotal: campos.valorTotal,
    parcelas,
    descricao: exigirDescricao(campos.descricao),
  };
  return { ...estado, comprasCartao: [...estado.comprasCartao, compra] };
}

export function pagarFatura(estado, campos) {
  const id = exigirIdUnico(estado, exigirId(campos.id));
  exigirId(campos.cartaoId);
  if (!estado.cartoes.some((cartao) => cartao.id === campos.cartaoId)) {
    throw new Error("cartao nao encontrado");
  }
  validarMes(campos.mesFatura);
  validarData(campos.data);
  const total = totalDaFatura(estado, campos.cartaoId, campos.mesFatura);
  if (total === 0) {
    throw new Error("fatura vazia");
  }
  const restante = restanteDaFatura(estado, campos.cartaoId, campos.mesFatura);
  if (restante === 0) {
    throw new Error("fatura ja paga");
  }
  const valor = campos.valor === undefined ? restante : campos.valor;
  exigirValorPositivo(valor);
  if (valor > restante) {
    throw new Error("valor maior que o restante da fatura");
  }
  const pagamento = {
    id,
    cartaoId: campos.cartaoId,
    mesFatura: campos.mesFatura,
    data: campos.data,
    valor,
  };
  return { ...estado, pagamentosFatura: [...estado.pagamentosFatura, pagamento] };
}

function colecaoDoTipo(tipo) {
  switch (tipo) {
    case "entrada":
      return "entradas";
    case "aVista":
      return "gastosAVista";
    case "compra":
      return "comprasCartao";
    case "pagamento":
      return "pagamentosFatura";
    default:
      throw new Error("tipo de lancamento invalido");
  }
}

function encontrarLancamento(estado, tipo, id) {
  exigirId(id);
  const colecao = colecaoDoTipo(tipo);
  const item = estado[colecao].find((lancamento) => lancamento.id === id);
  if (!item) {
    throw new Error("lancamento nao encontrado");
  }
  return { colecao, item };
}

export function editarLancamento(estado, tipo, id, campos) {
  const { colecao, item } = encontrarLancamento(estado, tipo, id);

  if (tipo === "compra") {
    const atualizado = {
      ...item,
      cartaoId: campos.cartaoId ?? item.cartaoId,
      data: campos.data ?? item.data,
      valorTotal: campos.valorTotal ?? item.valorTotal,
      parcelas: campos.parcelas ?? item.parcelas,
      descricao: campos.descricao ?? item.descricao,
    };
    if (!estado.cartoes.some((cartao) => cartao.id === atualizado.cartaoId)) {
      throw new Error("cartao nao encontrado");
    }
    validarData(atualizado.data);
    exigirValorPositivo(atualizado.valorTotal);
    exigirInteiro(atualizado.parcelas, "parcelas", { min: 1, max: 60 });
    atualizado.descricao = exigirDescricao(atualizado.descricao);
    const novoEstado = {
      ...estado,
      [colecao]: estado[colecao].map((lancamento) =>
        lancamento.id === id ? atualizado : lancamento
      ),
    };
    // A edicao nao pode deixar nenhuma fatura com pagamento acima do novo total.
    const mesesPagamento = new Set(
      estado.pagamentosFatura
        .filter((pagamento) => pagamento.cartaoId === atualizado.cartaoId)
        .map((pagamento) => pagamento.mesFatura)
    );
    for (const mes of mesesPagamento) {
      const pago = pagoDaFatura(estado, atualizado.cartaoId, mes);
      const totalAntes = totalDaFatura(estado, atualizado.cartaoId, mes);
      const totalDepois = totalDaFatura(novoEstado, atualizado.cartaoId, mes);
      if (pago > totalDepois && pago <= totalAntes) {
        throw new Error("edicao deixaria fatura com pagamento acima do total");
      }
    }
    return novoEstado;
  }

  if (tipo === "pagamento") {
    const atualizado = {
      ...item,
      data: campos.data ?? item.data,
      valor: campos.valor ?? item.valor,
    };
    validarData(atualizado.data);
    exigirValorPositivo(atualizado.valor);
    const total = totalDaFatura(estado, atualizado.cartaoId, atualizado.mesFatura);
    if (total === 0) {
      throw new Error("fatura vazia");
    }
    const pagoSemEste = pagoDaFaturaExcluindo(
      estado,
      atualizado.cartaoId,
      atualizado.mesFatura,
      id
    );
    if (atualizado.valor > total - pagoSemEste) {
      throw new Error("valor maior que o restante da fatura");
    }
    return {
      ...estado,
      [colecao]: estado[colecao].map((lancamento) =>
        lancamento.id === id ? atualizado : lancamento
      ),
    };
  }

  const atualizado = {
    ...item,
    data: campos.data ?? item.data,
    valor: campos.valor ?? item.valor,
    descricao: campos.descricao ?? item.descricao,
  };
  validarData(atualizado.data);
  exigirValorPositivo(atualizado.valor);
  atualizado.descricao = exigirDescricao(atualizado.descricao);
  return {
    ...estado,
    [colecao]: estado[colecao].map((lancamento) =>
      lancamento.id === id ? atualizado : lancamento
    ),
  };
}

export function removerLancamento(estado, tipo, id) {
  const { colecao } = encontrarLancamento(estado, tipo, id);
  return {
    ...estado,
    [colecao]: estado[colecao].filter((lancamento) => lancamento.id !== id),
  };
}
