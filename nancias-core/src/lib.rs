//! Núcleo de lógica do Nancias (Rust). Lógica pura, sem UI, sem relógio.
//!
//! Dinheiro em centavos (`i64`). Datas e meses são valores validados na
//! construção. O estado nunca é alterado no lugar: toda operação recebe
//! `&self` e devolve um novo `Estado`.

use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

/// Limite superior de dinheiro, em centavos (10^12).
pub const LIMITE_VALOR: i64 = 1_000_000_000_000;

// ---- erros ----

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Erro {
    DataInvalida(String),
    MesInvalido(String),
    MoedaInvalida(String),
    ValorInvalido,
    ParcelasInvalidas,
    DiaInvalido,
    NomeVazio,
    IdRepetido(String),
    IdInexistente(String),
    CartaoInexistente(String),
    CartaoEmUso(String),
    FaturaVazia,
    FaturaJaPaga,
    PagamentoAcimaDoRestante,
    FaturaPagaAcimaDoTotal,
    BackupInvalido(String),
    VersaoDesconhecida(u32),
}

impl fmt::Display for Erro {
    fn fmt(&self, _f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

impl std::error::Error for Erro {}

// ---- valores ----

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Centavos(pub i64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Data {
    ano: i32,
    mes: u8,
    dia: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Mes {
    ano: i32,
    mes: u8,
}

impl Serialize for Data {
    fn serialize<S: serde::Serializer>(&self, _s: S) -> Result<S::Ok, S::Error> {
        todo!()
    }
}

impl<'de> Deserialize<'de> for Data {
    fn deserialize<D: serde::Deserializer<'de>>(_d: D) -> Result<Self, D::Error> {
        todo!()
    }
}

impl Serialize for Mes {
    fn serialize<S: serde::Serializer>(&self, _s: S) -> Result<S::Ok, S::Error> {
        todo!()
    }
}

impl<'de> Deserialize<'de> for Mes {
    fn deserialize<D: serde::Deserializer<'de>>(_d: D) -> Result<Self, D::Error> {
        todo!()
    }
}

// ---- entidades ----

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Cartao {
    pub id: String,
    pub nome: String,
    pub limite: Centavos,
    pub dia_fechamento: u8,
    pub dia_vencimento: u8,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Entrada {
    pub id: String,
    pub data: Data,
    pub valor: Centavos,
    pub descricao: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GastoAVista {
    pub id: String,
    pub data: Data,
    pub valor: Centavos,
    pub descricao: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompraCartao {
    pub id: String,
    pub cartao_id: String,
    pub data: Data,
    pub valor_total: Centavos,
    pub parcelas: u32,
    pub descricao: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PagamentoFatura {
    pub id: String,
    pub cartao_id: String,
    pub mes_fatura: Mes,
    pub data: Data,
    pub valor: Centavos,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Estado {
    pub saldo_inicial: Centavos,
    pub cartoes: Vec<Cartao>,
    pub entradas: Vec<Entrada>,
    pub gastos_a_vista: Vec<GastoAVista>,
    pub compras_cartao: Vec<CompraCartao>,
    pub pagamentos_fatura: Vec<PagamentoFatura>,
}

impl Default for Estado {
    fn default() -> Self {
        todo!()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TipoLancamento {
    Entrada,
    AVista,
    Compra,
    Pagamento,
}

// ---- resultados ----

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusFatura {
    Vazia,
    Paga,
    Fechada,
    Aberta,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ItemFatura {
    pub compra_id: String,
    pub descricao: String,
    pub data: Data,
    pub parcela: u32,
    pub total_parcelas: u32,
    pub valor: Centavos,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SituacaoCompra {
    pub total_parcelas: u32,
    pub parcela_atual: u32,
    pub faltam: u32,
    pub valor_restante: Centavos,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PendenteResumo {
    pub mes_fatura: Mes,
    pub total: Centavos,
    pub restante: Centavos,
    pub status: StatusFatura,
    pub vencimento: Data,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResumoCartao {
    pub cartao_id: String,
    pub nome: String,
    pub limite: Centavos,
    pub limite_usado: Centavos,
    pub limite_disponivel: Centavos,
    pub pendente_total: Centavos,
    pub comprometido_futuro: Centavos,
    pub pendentes: Vec<PendenteResumo>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resumo {
    pub na_conta: Centavos,
    pub faturas_pendentes_total: Centavos,
    pub livre: Centavos,
    pub comprometido_futuro: Centavos,
    pub cartoes: Vec<ResumoCartao>,
}

// ---- Data ----

impl Data {
    pub fn novo(ano: i32, mes: u8, dia: u8) -> Result<Data, Erro> {
        todo!()
    }
    pub fn ano(self) -> i32 {
        self.ano
    }
    pub fn mes_do_ano(self) -> u8 {
        self.mes
    }
    pub fn dia(self) -> u8 {
        self.dia
    }
    pub fn mes(self) -> Mes {
        todo!()
    }
}

impl FromStr for Data {
    type Err = Erro;
    fn from_str(_s: &str) -> Result<Self, Self::Err> {
        todo!()
    }
}

impl fmt::Display for Data {
    fn fmt(&self, _f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

// ---- Mes ----

impl Mes {
    pub fn novo(ano: i32, mes: u8) -> Result<Mes, Erro> {
        todo!()
    }
    pub fn somar(self, n: i32) -> Mes {
        todo!()
    }
    pub fn ultimo_dia(self) -> u8 {
        todo!()
    }
}

impl FromStr for Mes {
    type Err = Erro;
    fn from_str(_s: &str) -> Result<Self, Self::Err> {
        todo!()
    }
}

impl fmt::Display for Mes {
    fn fmt(&self, _f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

// ---- funções livres ----

pub fn formatar_brl(_valor: Centavos) -> String {
    todo!()
}

pub fn ler_brl(_texto: &str) -> Result<Centavos, Erro> {
    todo!()
}

pub fn dividir_parcelas(_total: Centavos, _n: u32) -> Result<Vec<Centavos>, Erro> {
    todo!()
}

pub fn data_fechamento(_mes: Mes, _cartao: &Cartao) -> Data {
    todo!()
}

pub fn data_vencimento(_mes: Mes, _cartao: &Cartao) -> Data {
    todo!()
}

pub fn mes_da_fatura(_data_compra: Data, _cartao: &Cartao) -> Mes {
    todo!()
}

pub fn mes_fatura_aberta(_cartao: &Cartao, _hoje: Data) -> Mes {
    todo!()
}

pub fn exportar_backup(_estado: &Estado) -> String {
    todo!()
}

pub fn importar_backup(_texto: &str) -> Result<Estado, Erro> {
    todo!()
}

// ---- métodos de Estado ----

impl Estado {
    pub fn novo(_saldo_inicial: Centavos) -> Estado {
        todo!()
    }

    // consultas
    pub fn itens_da_fatura(&self, _cartao_id: &str, _mes: Mes) -> Result<Vec<ItemFatura>, Erro> {
        todo!()
    }
    pub fn total_da_fatura(&self, _cartao_id: &str, _mes: Mes) -> Result<Centavos, Erro> {
        todo!()
    }
    pub fn pago_da_fatura(&self, _cartao_id: &str, _mes: Mes) -> Result<Centavos, Erro> {
        todo!()
    }
    pub fn restante_da_fatura(&self, _cartao_id: &str, _mes: Mes) -> Result<Centavos, Erro> {
        todo!()
    }
    pub fn status_da_fatura(
        &self,
        _cartao_id: &str,
        _mes: Mes,
        _hoje: Data,
    ) -> Result<StatusFatura, Erro> {
        todo!()
    }
    pub fn faturas_pendentes(&self, _cartao_id: &str, _hoje: Data) -> Result<Vec<Mes>, Erro> {
        todo!()
    }
    pub fn situacao_da_compra(&self, _compra_id: &str) -> Result<SituacaoCompra, Erro> {
        todo!()
    }
    pub fn resumo(&self, _hoje: Data) -> Resumo {
        todo!()
    }

    // operações
    pub fn definir_saldo_inicial(&self, _valor: Centavos) -> Estado {
        todo!()
    }
    pub fn adicionar_cartao(&self, _cartao: Cartao) -> Result<Estado, Erro> {
        todo!()
    }
    pub fn editar_cartao(&self, _cartao: Cartao) -> Result<Estado, Erro> {
        todo!()
    }
    pub fn remover_cartao(&self, _id: &str) -> Result<Estado, Erro> {
        todo!()
    }
    pub fn adicionar_entrada(&self, _e: Entrada) -> Result<Estado, Erro> {
        todo!()
    }
    pub fn editar_entrada(&self, _e: Entrada) -> Result<Estado, Erro> {
        todo!()
    }
    pub fn adicionar_gasto_a_vista(&self, _g: GastoAVista) -> Result<Estado, Erro> {
        todo!()
    }
    pub fn editar_gasto_a_vista(&self, _g: GastoAVista) -> Result<Estado, Erro> {
        todo!()
    }
    pub fn adicionar_compra_cartao(&self, _c: CompraCartao) -> Result<Estado, Erro> {
        todo!()
    }
    pub fn editar_compra_cartao(&self, _c: CompraCartao) -> Result<Estado, Erro> {
        todo!()
    }
    pub fn pagar_fatura(
        &self,
        _id: &str,
        _cartao_id: &str,
        _mes_fatura: Mes,
        _data: Data,
        _valor: Option<Centavos>,
    ) -> Result<Estado, Erro> {
        todo!()
    }
    pub fn editar_pagamento(&self, _p: PagamentoFatura) -> Result<Estado, Erro> {
        todo!()
    }
    pub fn remover_lancamento(&self, _tipo: TipoLancamento, _id: &str) -> Result<Estado, Erro> {
        todo!()
    }
}
