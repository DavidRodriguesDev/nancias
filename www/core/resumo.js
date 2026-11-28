// Resumo da tela inicial, sempre calculado.

import { mesDaFatura, dataVencimento } from "./datas.js";
import {
  mesesComMovimento,
  restanteDaFatura,
  statusDaFatura,
  totalDaFatura,
  faturasPendentes,
} from "./faturas.js";

function resumoDoCartao(estado, cartao, hoje) {
  const mesAberta = mesDaFatura(hoje, cartao);
  let limiteUsado = 0;
  let pendenteTotal = 0;
  let comprometidoFuturo = 0;
  for (const mes of mesesComMovimento(estado, cartao.id)) {
    const restante = restanteDaFatura(estado, cartao.id, mes);
    limiteUsado += restante;
    if (restante === 0) {
      continue;
    }
    if (mes <= mesAberta) {
      pendenteTotal += restante;
    } else {
      comprometidoFuturo += restante;
    }
  }

  const pendentes = faturasPendentes(estado, cartao.id, hoje).map((mes) => ({
    mesFatura: mes,
    total: totalDaFatura(estado, cartao.id, mes),
    restante: restanteDaFatura(estado, cartao.id, mes),
    status: statusDaFatura(estado, cartao.id, mes, hoje),
    vencimento: dataVencimento(mes, cartao),
  }));

  return {
    cartaoId: cartao.id,
    nome: cartao.nome,
    limite: cartao.limite,
    limiteUsado,
    limiteDisponivel: cartao.limite - limiteUsado,
    pendenteTotal,
    comprometidoFuturo,
    pendentes,
  };
}

export function resumo(estado, hoje) {
  const naConta =
    estado.saldoInicial +
    estado.entradas.reduce((soma, entrada) => soma + entrada.valor, 0) -
    estado.gastosAVista.reduce((soma, gasto) => soma + gasto.valor, 0) -
    estado.pagamentosFatura.reduce((soma, pagamento) => soma + pagamento.valor, 0);

  const cartoes = estado.cartoes.map((cartao) => resumoDoCartao(estado, cartao, hoje));
  const faturasPendentesTotal = cartoes.reduce(
    (soma, cartao) => soma + cartao.pendenteTotal,
    0
  );
  const comprometidoFuturo = cartoes.reduce(
    (soma, cartao) => soma + cartao.comprometidoFuturo,
    0
  );

  return {
    naConta,
    faturasPendentesTotal,
    livre: naConta - faturasPendentesTotal,
    comprometidoFuturo,
    cartoes,
  };
}
