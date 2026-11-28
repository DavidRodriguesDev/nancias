// Exportacao e importacao de backup em JSON.

import { validarData, validarMes } from "./datas.js";
import { exigirInteiro } from "./comum.js";

const VERSAO = 1;

export function exportarBackup(estado) {
  return JSON.stringify({ versao: VERSAO, estado });
}

function exigirLista(valor, campo) {
  if (!Array.isArray(valor)) {
    throw new Error(`campo ${campo} deve ser uma lista`);
  }
  return valor;
}

function exigirTexto(valor, campo) {
  if (typeof valor !== "string" || valor.length === 0) {
    throw new Error(`campo ${campo} invalido`);
  }
  return valor;
}

function exigirDescricao(valor, campo) {
  if (valor === undefined || valor === null) {
    return "";
  }
  if (typeof valor !== "string") {
    throw new Error(`campo ${campo} invalido`);
  }
  return valor;
}

function validarEstrutura(estado) {
  if (typeof estado !== "object" || estado === null || Array.isArray(estado)) {
    throw new Error("estado invalido");
  }
  for (const campo of [
    "saldoInicial",
    "cartoes",
    "entradas",
    "gastosAVista",
    "comprasCartao",
    "pagamentosFatura",
  ]) {
    if (!(campo in estado)) {
      throw new Error(`campo ${campo} faltando`);
    }
  }
  exigirInteiro(estado.saldoInicial, "saldo inicial");

  const cartoes = exigirLista(estado.cartoes, "cartoes").map((item) => {
    exigirTexto(item.id, "cartao.id");
    exigirTexto(item.nome, "cartao.nome");
    exigirInteiro(item.limite, "cartao.limite", { min: 0 });
    exigirInteiro(item.diaFechamento, "cartao.diaFechamento", { min: 1, max: 31 });
    exigirInteiro(item.diaVencimento, "cartao.diaVencimento", { min: 1, max: 31 });
    return {
      id: item.id,
      nome: item.nome,
      limite: item.limite,
      diaFechamento: item.diaFechamento,
      diaVencimento: item.diaVencimento,
    };
  });

  const entradas = exigirLista(estado.entradas, "entradas").map((item) => {
    exigirTexto(item.id, "entrada.id");
    validarData(item.data);
    exigirInteiro(item.valor, "entrada.valor", { min: 1 });
    const descricao = exigirDescricao(item.descricao, "entrada.descricao");
    return {
      id: item.id,
      data: item.data,
      valor: item.valor,
      descricao,
    };
  });

  const gastosAVista = exigirLista(estado.gastosAVista, "gastosAVista").map((item) => {
    exigirTexto(item.id, "gasto.id");
    validarData(item.data);
    exigirInteiro(item.valor, "gasto.valor", { min: 1 });
    const descricao = exigirDescricao(item.descricao, "gasto.descricao");
    return {
      id: item.id,
      data: item.data,
      valor: item.valor,
      descricao,
    };
  });

  const comprasCartao = exigirLista(estado.comprasCartao, "comprasCartao").map((item) => {
    exigirTexto(item.id, "compra.id");
    exigirTexto(item.cartaoId, "compra.cartaoId");
    validarData(item.data);
    exigirInteiro(item.valorTotal, "compra.valorTotal", { min: 1 });
    exigirInteiro(item.parcelas, "compra.parcelas", { min: 1, max: 60 });
    const descricao = exigirDescricao(item.descricao, "compra.descricao");
    return {
      id: item.id,
      cartaoId: item.cartaoId,
      data: item.data,
      valorTotal: item.valorTotal,
      parcelas: item.parcelas,
      descricao,
    };
  });

  const pagamentosFatura = exigirLista(estado.pagamentosFatura, "pagamentosFatura").map(
    (item) => {
      exigirTexto(item.id, "pagamento.id");
      exigirTexto(item.cartaoId, "pagamento.cartaoId");
      validarMes(item.mesFatura);
      validarData(item.data);
      exigirInteiro(item.valor, "pagamento.valor", { min: 1 });
      return {
        id: item.id,
        cartaoId: item.cartaoId,
        mesFatura: item.mesFatura,
        data: item.data,
        valor: item.valor,
      };
    }
  );

  return {
    saldoInicial: estado.saldoInicial,
    cartoes,
    entradas,
    gastosAVista,
    comprasCartao,
    pagamentosFatura,
  };
}

export function importarBackup(texto) {
  let dados;
  try {
    dados = JSON.parse(texto);
  } catch {
    throw new Error("backup invalido: JSON quebrado");
  }
  if (typeof dados !== "object" || dados === null || Array.isArray(dados)) {
    throw new Error("backup invalido");
  }
  if (!("versao" in dados)) {
    throw new Error("backup sem versao");
  }
  if (dados.versao !== VERSAO) {
    throw new Error("versao de backup desconhecida");
  }
  if (!("estado" in dados)) {
    throw new Error("campo estado faltando");
  }
  return validarEstrutura(dados.estado);
}
