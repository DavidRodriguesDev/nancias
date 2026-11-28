// Validacoes e buscas compartilhadas pelas operacoes.

export function exigirInteiro(valor, campo, opcoes = {}) {
  if (!Number.isInteger(valor)) {
    throw new Error(`${campo} deve ser um numero inteiro`);
  }
  if (opcoes.min !== undefined && valor < opcoes.min) {
    throw new Error(`${campo} invalido`);
  }
  if (opcoes.max !== undefined && valor > opcoes.max) {
    throw new Error(`${campo} invalido`);
  }
  return valor;
}

export function exigirValorPositivo(valor) {
  if (!Number.isInteger(valor) || valor <= 0) {
    throw new Error("valor deve ser inteiro e maior que zero");
  }
  return valor;
}

export function exigirId(id) {
  if (typeof id !== "string" || id.length === 0) {
    throw new Error("id invalido");
  }
  return id;
}

export function exigirDescricao(descricao) {
  if (descricao === undefined || descricao === null) {
    return "";
  }
  if (typeof descricao !== "string") {
    throw new Error("descricao invalida");
  }
  return descricao;
}

export function acharCartao(estado, cartaoId) {
  const cartao = estado.cartoes.find((item) => item.id === cartaoId);
  if (!cartao) {
    throw new Error("cartao nao encontrado");
  }
  return cartao;
}

export function todosOsIds(estado) {
  return [
    ...estado.cartoes,
    ...estado.entradas,
    ...estado.gastosAVista,
    ...estado.comprasCartao,
    ...estado.pagamentosFatura,
  ].map((item) => item.id);
}

export function exigirIdUnico(estado, id) {
  if (todosOsIds(estado).includes(id)) {
    throw new Error("id repetido");
  }
  return id;
}
