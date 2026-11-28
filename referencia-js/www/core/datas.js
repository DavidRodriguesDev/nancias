// Datas "AAAA-MM-DD" e meses "AAAA-MM" como strings. Sem Date, sem fuso.

const MES_REGEX = /^(\d{4})-(\d{2})$/;
const DATA_REGEX = /^(\d{4})-(\d{2})-(\d{2})$/;

function bissexto(ano) {
  return (ano % 4 === 0 && ano % 100 !== 0) || ano % 400 === 0;
}

function diasNoMes(ano, mes) {
  const dias = [31, bissexto(ano) ? 29 : 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
  return dias[mes - 1];
}

function formatarMes(ano, mes) {
  return `${String(ano).padStart(4, "0")}-${String(mes).padStart(2, "0")}`;
}

function formatarData(ano, mes, dia) {
  return `${String(ano).padStart(4, "0")}-${String(mes).padStart(2, "0")}-${String(
    dia
  ).padStart(2, "0")}`;
}

export function validarMes(mes) {
  if (typeof mes !== "string") {
    throw new Error("mes invalido");
  }
  const casamento = MES_REGEX.exec(mes);
  if (!casamento) {
    throw new Error("mes invalido");
  }
  const numero = Number(casamento[2]);
  if (numero < 1 || numero > 12) {
    throw new Error("mes invalido");
  }
  return { ano: Number(casamento[1]), mes: numero };
}

export function validarData(data) {
  if (typeof data !== "string") {
    throw new Error("data invalida");
  }
  const casamento = DATA_REGEX.exec(data);
  if (!casamento) {
    throw new Error("data invalida");
  }
  const ano = Number(casamento[1]);
  const mes = Number(casamento[2]);
  const dia = Number(casamento[3]);
  if (mes < 1 || mes > 12) {
    throw new Error("data invalida");
  }
  if (dia < 1 || dia > diasNoMes(ano, mes)) {
    throw new Error("data invalida");
  }
  return { ano, mes, dia };
}

export function ultimoDiaDoMes(mes) {
  const { ano, mes: numero } = validarMes(mes);
  return diasNoMes(ano, numero);
}

export function somarMeses(mes, n) {
  const { ano, mes: numero } = validarMes(mes);
  if (!Number.isInteger(n)) {
    throw new Error("quantidade de meses deve ser inteira");
  }
  const total = ano * 12 + (numero - 1) + n;
  const novoAno = Math.floor(total / 12);
  const novoMes = total - novoAno * 12 + 1;
  return formatarMes(novoAno, novoMes);
}

export function dataFechamento(mesFatura, cartao) {
  const { ano, mes } = validarMes(mesFatura);
  const dia = Math.min(cartao.diaFechamento, diasNoMes(ano, mes));
  return formatarData(ano, mes, dia);
}

export function dataVencimento(mesFatura, cartao) {
  validarMes(mesFatura);
  const mesVencimento =
    cartao.diaVencimento > cartao.diaFechamento
      ? mesFatura
      : somarMeses(mesFatura, 1);
  const { ano, mes } = validarMes(mesVencimento);
  const dia = Math.min(cartao.diaVencimento, diasNoMes(ano, mes));
  return formatarData(ano, mes, dia);
}

export function mesDaFatura(dataCompra, cartao) {
  const { ano, mes, dia } = validarData(dataCompra);
  const fechamento = Math.min(cartao.diaFechamento, diasNoMes(ano, mes));
  const mesCompra = formatarMes(ano, mes);
  return dia <= fechamento ? mesCompra : somarMeses(mesCompra, 1);
}

export function mesFaturaAberta(cartao, hoje) {
  return mesDaFatura(hoje, cartao);
}
