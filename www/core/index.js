// Núcleo da Fase 1. Tudo é exportado por aqui.

export { formatarBRL, lerBRL } from "./dinheiro.js";
export {
  validarData,
  validarMes,
  ultimoDiaDoMes,
  somarMeses,
  dataFechamento,
  dataVencimento,
  mesDaFatura,
  mesFaturaAberta,
} from "./datas.js";
export { dividirParcelas } from "./parcelas.js";
export {
  diferencaEmMeses,
  mesesComMovimento,
  itensDaFatura,
  totalDaFatura,
  pagoDaFatura,
  pagoDaFaturaExcluindo,
  restanteDaFatura,
  statusDaFatura,
  faturasPendentes,
  situacaoDaCompra,
} from "./faturas.js";
export { resumo } from "./resumo.js";
export {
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
} from "./operacoes.js";
export { exportarBackup, importarBackup } from "./backup.js";
