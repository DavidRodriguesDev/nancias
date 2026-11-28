# Nancias

App de finanças pessoais 100% local (sem internet, sem conta, sem servidor) para
Android (Poco X7 Pro), empacotado em APK com Capacitor. Este documento é a fonte da
verdade: os testes do `/tdd` saem daqui.

## Ideia central

A fatura do cartão já é gasto do mês. O app mostra o que há na conta, o que está
comprometido nas faturas em aberto e o que sobra de verdade ("livre").

Exemplo: conta com 1.500,00, fatura do cartão A com 200,00 e do cartão B com 100,00
→ livre = 1.200,00.

## Fases

- **Fase 1 (`/tdd`)**: núcleo de lógica em `www/core/`. JS puro, só funções, sem DOM,
  sem dependências, testado com `npm test`. É o único escopo do `/tdd`.
- **Fase 2 (depois, fora do `/tdd`)**: interface em `www/` e APK com Capacitor.

---

## Fase 1: núcleo

### Convenções

- ES modules (`"type": "module"` no `package.json`). Zero dependências.
- Testes em `tests/*.test.js` com `node:test` e `node:assert/strict`.
  `npm test` roda `node --test`.
- Tudo é exportado por `www/core/index.js`. Os arquivos internos são livres.
- Nomes de funções e campos em português, camelCase, sem acentos.
- Dinheiro sempre em **centavos inteiros**. Datas como string `AAAA-MM-DD`.
  Mês de fatura como string `AAAA-MM`.
- O núcleo nunca lê o relógio nem o fuso: "hoje" entra como parâmetro.
- Funções puras e imutáveis: nunca alteram o estado recebido, devolvem um novo.
- Nenhum dado derivado é guardado no estado. Faturas, saldos e parcelas são sempre
  calculados a partir dos lançamentos.
- Erros: `throw new Error("mensagem em português")`.
- IDs vêm de quem chama (a UI usa `crypto.randomUUID()`). ID repetido é erro.

### Estado

```js
{
  saldoInicial: 0,            // centavos, pode ser negativo
  cartoes: [{ id, nome, limite, diaFechamento, diaVencimento }],
  entradas: [{ id, data, valor, descricao }],
  gastosAVista: [{ id, data, valor, descricao }],
  comprasCartao: [{ id, cartaoId, data, valorTotal, parcelas, descricao }],
  pagamentosFatura: [{ id, cartaoId, mesFatura, data, valor }]
}
```

### Dinheiro

- `formatarBRL(centavos)` → `"R$ 1.234,56"`; negativo `"-R$ 1,00"`; zero `"R$ 0,00"`.
  Espaço comum (não o não separável).
- `lerBRL(texto)` → centavos. Aceita `"1.234,56"`, `"1234,56"`, `"12,5"` (= 1250),
  `"12"` (= 1200), `"R$ 12,00"`. Rejeita vazio, negativo, letras e mais de 2 casas.

### Datas e fechamento

- `ultimoDiaDoMes(mes)` (considera ano bissexto).
- `somarMeses(mes, n)` (n pode ser negativo; vira o ano corretamente).
- `dataFechamento(mesFatura, cartao)`: `diaFechamento` limitado ao último dia do mês
  (fechamento 31 em fevereiro = 28 ou 29).
- `dataVencimento(mesFatura, cartao)`: vence no mesmo mês do fechamento se
  `diaVencimento > diaFechamento`, senão no mês seguinte. Dia limitado ao último do mês.
- `mesDaFatura(dataCompra, cartao)`: compra feita **até o dia do fechamento
  (inclusive)** entra na fatura que fecha naquele mês; depois, na do mês seguinte.
- `mesFaturaAberta(cartao, hoje)`: o mês da fatura em que uma compra feita hoje cairia.

### Parcelas

- `dividirParcelas(total, n)` → array de `n` inteiros que soma exatamente `total`.
  Os centavos que sobram vão 1 a 1 para as primeiras parcelas.
  Ex.: 10000 em 3 → `[3334, 3333, 3333]`.
- A parcela `k` (1 a n) de uma compra cai na fatura `mesDaFatura(...)` somado de `k-1` meses.

### Faturas

- `itensDaFatura(estado, cartaoId, mesFatura)` →
  `[{ compraId, descricao, data, parcela, totalParcelas, valor }]`, ordenado por data
  da compra e depois por id.
- `totalDaFatura`, `pagoDaFatura`, `restanteDaFatura` (total − pago), todos com
  `(estado, cartaoId, mesFatura)`.
- `statusDaFatura(estado, cartaoId, mesFatura, hoje)`:
  - `"vazia"` se o total é 0;
  - `"paga"` se o restante é 0;
  - `"fechada"` se `hoje` é depois da data de fechamento;
  - `"aberta"` nos demais casos.
- `faturasPendentes(estado, cartaoId, hoje)` → lista de meses ordenada: todas com
  `mesFatura <= mesFaturaAberta(cartao, hoje)` e restante > 0. Ou seja, as fechadas
  não pagas mais a que está aberta. As faturas dos meses seguintes **não** entram.
  Quando a fatura aberta fecha, a seguinte passa a ser a aberta e já traz as parcelas
  que ficaram.

### Compras no cartão

- `situacaoDaCompra(estado, compraId)` → `{ totalParcelas, parcelaAtual, faltam, valorRestante }`.
  Uma parcela está paga quando a fatura dela tem restante 0. `faltam` = parcelas
  em faturas com restante > 0. `parcelaAtual` = `totalParcelas - faltam + 1`
  (ou `totalParcelas` se `faltam` for 0). `valorRestante` = soma das parcelas não pagas.

### Resumo (tela inicial)

`resumo(estado, hoje)` →

```js
{
  naConta,               // saldoInicial + entradas − gastosAVista − pagamentosFatura
  faturasPendentesTotal, // soma dos restantes das faturas pendentes de todos os cartões
  livre,                 // naConta − faturasPendentesTotal
  comprometidoFuturo,    // restante das faturas depois da aberta, todos os cartões
  cartoes: [{
    cartaoId, nome, limite,
    limiteUsado,         // soma dos restantes de TODAS as faturas do cartão
    limiteDisponivel,    // limite − limiteUsado (pode ficar negativo)
    pendenteTotal,
    comprometidoFuturo,
    pendentes: [{ mesFatura, total, restante, status, vencimento }]
  }]
}
```

### Operações (retornam novo estado)

- `estadoVazio(saldoInicial = 0)`, `definirSaldoInicial(estado, valor)`.
- `adicionarCartao`, `editarCartao`, `removerCartao`. Validações: nome não vazio,
  limite inteiro ≥ 0, dias entre 1 e 31. Remover cartão com compras ou pagamentos é erro.
- `adicionarEntrada(estado, { id, data, valor, descricao })`
- `adicionarGastoAVista(estado, { id, data, valor, descricao })`
- `adicionarCompraCartao(estado, { id, cartaoId, data, valorTotal, parcelas, descricao })`:
  cartão precisa existir, `parcelas` inteiro de 1 a 60, valor inteiro > 0.
  Compra acima do limite é aceita (a UI avisa).
- `pagarFatura(estado, { id, cartaoId, mesFatura, data, valor })`: `valor` omitido =
  restante da fatura. Valor maior que o restante é erro. Fatura vazia é erro.
  Pagar tira da conta e reduz o restante, sem contar duas vezes.
- `editarLancamento(estado, tipo, id, campos)` e `removerLancamento(estado, tipo, id)`,
  com `tipo` em `"entrada" | "aVista" | "compra" | "pagamento"`. Id inexistente é erro.
- Em todas: data inválida (ex.: `2026-02-30`) é erro; valor não inteiro ou ≤ 0 é erro.

### Backup

- `exportarBackup(estado)` → string JSON `{ "versao": 1, "estado": {...} }`.
- `importarBackup(texto)` → estado. Valida estrutura e tipos; JSON inválido, versão
  desconhecida ou campo faltando = erro claro. Ida e volta devolve estado igual.

### Casos que os testes devem cobrir

- O exemplo da ideia central (1.500 − 200 − 100 = 1.200).
- Compra no dia do fechamento (fica na fatura do mês) e no dia seguinte (mês seguinte).
- Fechamento dia 31 em fevereiro, comum e bissexto.
- Parcelas atravessando a virada do ano (compra em novembro em 4x).
- `dividirParcelas` com resto (10000 em 3) e sem resto.
- Virada do mês: compra de 600,00 em 3x no dia 5 com fechamento dia 10. Com `hoje`
  dia 8, só a fatura 1 está pendente; com `hoje` dia 12, a fatura 1 (fechada, não paga)
  e a fatura 2 (já aberta, com a parcela 2) estão pendentes, e a 3 é comprometido futuro.
- Pagamento total e parcial; pagamento maior que o restante; pagar duas vezes.
- Vencimento no mês seguinte quando `diaVencimento <= diaFechamento`.
- `situacaoDaCompra` antes, durante e depois de pagar parcelas ("parcela 3/10, faltam 8").
- Editar o valor ou as parcelas de uma compra recalcula faturas e resumo.
- Remover cartão com compras (erro) e sem (ok).
- Imutabilidade: o estado de entrada não muda depois de qualquer operação.
- Backup: ida e volta, JSON quebrado, versão errada.
- `formatarBRL` e `lerBRL` com os exemplos acima, incluindo entradas inválidas.

---

## Fase 2: interface e APK (fora do `/tdd`)

- Arquivos estáticos em `www/` sem bundler, usando `www/core/` direto. Capacitor com
  `webDir: "www"`. Android, API mínima 24, alvo na API mais recente estável.
- **Visual**: fundo `#000`, texto e números `#fff`, mais nada de cor. Texto secundário e
  separadores em branco com opacidade menor. Tema escuro fixo, barra de status preta,
  `theme-color` preto, números grandes com `font-variant-numeric: tabular-nums`,
  fonte do sistema, minimalista.
- **Início**: três números grandes (na conta, faturas em aberto, livre), depois um card
  por cartão (fatura pendente, limite usado e disponível, comprometido futuro) e os
  últimos movimentos.
- **Cartão**: faturas mês a mês com vencimento e status, compras com "parcela 3/10 ·
  faltam 7", botão de pagar fatura.
- **Lançar** (botão fixo "+"): entrada, gasto à vista ou compra no cartão. Campo de
  valor com teclado numérico formatando enquanto digita; hoje como data padrão.
- **Ajustes**: cartões (criar, editar, remover), saldo inicial, exportar e importar backup.
- **Persistência**: salvar o estado (JSON) no armazenamento do app a cada alteração e
  carregar ao abrir. Nada sai do aparelho.
- Aviso na tela quando uma compra passar do limite do cartão.
