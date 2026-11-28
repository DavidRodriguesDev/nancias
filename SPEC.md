# Nancias (Rust)

App de finanças pessoais 100% local para Android (Poco X7 Pro, arm64), todo em Rust,
com interface estilo terminal (fundo preto, texto branco, fonte monoespaçada).

Esta é a segunda versão. A primeira, em JS, está em `referencia-js/` e **é a referência
de comportamento**: as regras de negócio estão em `referencia-js/SPEC.md` e os 54 testes
em `referencia-js/tests/`. Este documento define só o que muda ao portar para Rust.

## Fases

- **Fase 1 (`/tdd`)**: crate `nancias-core`, lógica pura, sem UI, testada com
  `cargo test -p nancias-core`. É o único escopo do `/tdd`.
- **Fase 2 (depois)**: crate `nancias-app`, UI estilo terminal com egui, rodando primeiro
  no desktop.
- **Fase 3 (depois)**: empacotar como APK.

---

## Fase 1: `nancias-core`

### Regras

- Todas as regras de negócio de `referencia-js/SPEC.md` valem sem mudança: fechamento,
  vencimento, divisão de parcelas, status de fatura, faturas pendentes, situação da
  compra, resumo, validações e backup. Em dúvida, valem o SPEC JS e os testes JS.
- Dependências: só `serde` (com `derive`) e `serde_json`. Mais nada.
- Nenhum acesso a relógio ou fuso: `hoje` entra como parâmetro. Nada de `chrono`.
- Dinheiro em centavos, `i64`. Valor acima de 10^12 centavos é `Erro::ValorInvalido`.
- O estado nunca é alterado no lugar: toda operação recebe `&self` e devolve um novo
  `Estado`. A imutabilidade é garantida pelo compilador, então não há teste para isso.
- Testes de integração em `nancias-core/tests/*.rs`, usando só a API pública
  (`use nancias_core::*`). Verificar erros por variante (`matches!`), nunca por texto.

### O que muda em relação ao JS

1. `hoje` é um `Data`, que só existe se for válido. Não há teste de `hoje` inválido.
2. `importar_backup` também rejeita: ids repetidos dentro da mesma coleção, compra ou
   pagamento apontando para cartão inexistente, e fatura com pago acima do total.
3. `editar_compra_cartao` e `remover_lancamento` de compra devolvem
   `Erro::FaturaPagaAcimaDoTotal` se deixarem alguma fatura com pago acima do novo total.
   Trocar o `cartao_id` de uma compra segue a mesma regra.
4. IDs repetidos continuam checados por coleção, não globalmente.
5. O JSON do backup mantém o formato da versão JS (`camelCase`, datas como texto
   `AAAA-MM-DD`, meses como `AAAA-MM`, `"versao": 1`), para ser compatível.

### API pública

O esqueleto abaixo (tipos e funções com `todo!()`) é criado **primeiro**, em um commit
`chore:`. Os commits `spec:` só contêm testes. A implementação preenche o esqueleto
sem mudar nenhuma assinatura.

```rust
// ---- erros ----
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Erro {
    DataInvalida(String), MesInvalido(String), MoedaInvalida(String),
    ValorInvalido, ParcelasInvalidas, DiaInvalido, NomeVazio,
    IdRepetido(String), IdInexistente(String), CartaoInexistente(String),
    CartaoEmUso(String), FaturaVazia, FaturaJaPaga, PagamentoAcimaDoRestante,
    FaturaPagaAcimaDoTotal, BackupInvalido(String), VersaoDesconhecida(u32),
}
// impl Display (mensagens em português) e std::error::Error

// ---- valores ----
pub struct Centavos(pub i64);        // Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord
pub struct Data { /* ano: i32, mes: u8, dia: u8 */ }   // Copy, Ord, Debug
pub struct Mes  { /* ano: i32, mes: u8 */ }            // Copy, Ord, Debug
// Data::novo(ano: i32, mes: u8, dia: u8) -> Result<Data, Erro>
// Data: ano(), mes_do_ano(), dia(), mes() -> Mes; FromStr e Display "AAAA-MM-DD"
// Mes::novo(ano: i32, mes: u8) -> Result<Mes, Erro>; somar(self, n: i32) -> Mes;
// Mes::ultimo_dia(self) -> u8 (bissexto); FromStr e Display "AAAA-MM"

// ---- entidades (campos públicos; Clone, Debug, PartialEq, Serialize, Deserialize) ----
pub struct Cartao { pub id: String, pub nome: String, pub limite: Centavos,
                    pub dia_fechamento: u8, pub dia_vencimento: u8 }
pub struct Entrada { pub id: String, pub data: Data, pub valor: Centavos, pub descricao: String }
pub struct GastoAVista { pub id: String, pub data: Data, pub valor: Centavos, pub descricao: String }
pub struct CompraCartao { pub id: String, pub cartao_id: String, pub data: Data,
                          pub valor_total: Centavos, pub parcelas: u32, pub descricao: String }
pub struct PagamentoFatura { pub id: String, pub cartao_id: String, pub mes_fatura: Mes,
                             pub data: Data, pub valor: Centavos }
pub struct Estado { pub saldo_inicial: Centavos, pub cartoes: Vec<Cartao>,
                    pub entradas: Vec<Entrada>, pub gastos_a_vista: Vec<GastoAVista>,
                    pub compras_cartao: Vec<CompraCartao>,
                    pub pagamentos_fatura: Vec<PagamentoFatura> }   // Default = vazio
pub enum TipoLancamento { Entrada, AVista, Compra, Pagamento }

// ---- resultados ----
pub enum StatusFatura { Vazia, Paga, Fechada, Aberta }
pub struct ItemFatura { pub compra_id: String, pub descricao: String, pub data: Data,
                        pub parcela: u32, pub total_parcelas: u32, pub valor: Centavos }
pub struct SituacaoCompra { pub total_parcelas: u32, pub parcela_atual: u32,
                            pub faltam: u32, pub valor_restante: Centavos }
pub struct PendenteResumo { pub mes_fatura: Mes, pub total: Centavos, pub restante: Centavos,
                            pub status: StatusFatura, pub vencimento: Data }
pub struct ResumoCartao { pub cartao_id: String, pub nome: String, pub limite: Centavos,
                          pub limite_usado: Centavos, pub limite_disponivel: Centavos,
                          pub pendente_total: Centavos, pub comprometido_futuro: Centavos,
                          pub pendentes: Vec<PendenteResumo> }
pub struct Resumo { pub na_conta: Centavos, pub faturas_pendentes_total: Centavos,
                    pub livre: Centavos, pub comprometido_futuro: Centavos,
                    pub cartoes: Vec<ResumoCartao> }

// ---- funções livres ----
pub fn formatar_brl(valor: Centavos) -> String;               // "R$ 1.234,56", "-R$ 1,00"
pub fn ler_brl(texto: &str) -> Result<Centavos, Erro>;
pub fn dividir_parcelas(total: Centavos, n: u32) -> Result<Vec<Centavos>, Erro>;
pub fn data_fechamento(mes: Mes, cartao: &Cartao) -> Data;
pub fn data_vencimento(mes: Mes, cartao: &Cartao) -> Data;
pub fn mes_da_fatura(data_compra: Data, cartao: &Cartao) -> Mes;
pub fn mes_fatura_aberta(cartao: &Cartao, hoje: Data) -> Mes;
pub fn exportar_backup(estado: &Estado) -> String;
pub fn importar_backup(texto: &str) -> Result<Estado, Erro>;

// ---- métodos de Estado: consultas ----
impl Estado {
    pub fn novo(saldo_inicial: Centavos) -> Estado;
    pub fn itens_da_fatura(&self, cartao_id: &str, mes: Mes) -> Result<Vec<ItemFatura>, Erro>;
    pub fn total_da_fatura(&self, cartao_id: &str, mes: Mes) -> Result<Centavos, Erro>;
    pub fn pago_da_fatura(&self, cartao_id: &str, mes: Mes) -> Result<Centavos, Erro>;
    pub fn restante_da_fatura(&self, cartao_id: &str, mes: Mes) -> Result<Centavos, Erro>;
    pub fn status_da_fatura(&self, cartao_id: &str, mes: Mes, hoje: Data) -> Result<StatusFatura, Erro>;
    pub fn faturas_pendentes(&self, cartao_id: &str, hoje: Data) -> Result<Vec<Mes>, Erro>;
    pub fn situacao_da_compra(&self, compra_id: &str) -> Result<SituacaoCompra, Erro>;
    pub fn resumo(&self, hoje: Data) -> Resumo;

    // ---- operações: devolvem um novo Estado ----
    pub fn definir_saldo_inicial(&self, valor: Centavos) -> Estado;
    pub fn adicionar_cartao(&self, cartao: Cartao) -> Result<Estado, Erro>;
    pub fn editar_cartao(&self, cartao: Cartao) -> Result<Estado, Erro>;      // casa por id
    pub fn remover_cartao(&self, id: &str) -> Result<Estado, Erro>;
    pub fn adicionar_entrada(&self, e: Entrada) -> Result<Estado, Erro>;
    pub fn editar_entrada(&self, e: Entrada) -> Result<Estado, Erro>;
    pub fn adicionar_gasto_a_vista(&self, g: GastoAVista) -> Result<Estado, Erro>;
    pub fn editar_gasto_a_vista(&self, g: GastoAVista) -> Result<Estado, Erro>;
    pub fn adicionar_compra_cartao(&self, c: CompraCartao) -> Result<Estado, Erro>;
    pub fn editar_compra_cartao(&self, c: CompraCartao) -> Result<Estado, Erro>;
    pub fn pagar_fatura(&self, id: &str, cartao_id: &str, mes_fatura: Mes, data: Data,
                        valor: Option<Centavos>) -> Result<Estado, Erro>;     // None = restante
    pub fn editar_pagamento(&self, p: PagamentoFatura) -> Result<Estado, Erro>;
    pub fn remover_lancamento(&self, tipo: TipoLancamento, id: &str) -> Result<Estado, Erro>;
}
```

### Casos que os testes devem cobrir

Portar **todos** os 54 testes de `referencia-js/tests/` com os mesmos cenários e valores,
adaptando só a API. Além deles:

- `Data::novo` com 30 de fevereiro, mês 13, dia 0; `FromStr` com `"2026-1-1"`.
- `Mes::somar` com valores negativos e atravessando o ano; `Mes::ultimo_dia` em 1900, 2000
  e 2024.
- `importar_backup` com id repetido, compra apontando para cartão inexistente, pagamento
  apontando para cartão inexistente e fatura com pago acima do total.
- Round-trip: `importar_backup(exportar_backup(e)) == e`, e o JSON exportado contém
  `"versao":1` e chaves em `camelCase`.
- Editar e remover compra que deixaria fatura paga acima do total, e trocar o cartão
  da compra.
- Compra no dia seguinte ao fechamento vai para o mês seguinte (explícito).

---

## Fase 2: `nancias-app` (fora do `/tdd`)

- Crate com egui/eframe, usando `nancias-core`. Roda no desktop (`cargo run -p nancias-app`)
  para iterar rápido e depois vira APK.
- **Visual de terminal**: fundo `#000`, texto `#fff`, fonte monoespaçada, sem outra cor,
  bordas e separadores em caracteres (`─ │ ┌ ┐`), cursor `█`, números grandes alinhados.
- **Interação**: menu numerado e linhas tocáveis em forma de comando
  (`> lancar entrada`, `> pagar fatura`). Teclado numérico desenhado pelo próprio app para
  valores e datas, sem depender do teclado do sistema. O teclado do sistema só para
  descrições.
- **Início** como saída de comando: `na conta`, `faturas`, `livre` e uma linha por cartão.
- **Persistência**: JSON do estado no diretório interno do app, a cada alteração, com
  escrita atômica (arquivo temporário e renomear).
- **Backup**: exportar e importar o JSON do `exportar_backup`.

## Fase 3: APK

- Build para `aarch64-linux-android` com NDK, instalação por `adb`.
