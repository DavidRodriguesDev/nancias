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
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Erro::DataInvalida(d) => write!(f, "data invalida: {d}"),
            Erro::MesInvalido(m) => write!(f, "mes invalido: {m}"),
            Erro::MoedaInvalida(m) => write!(f, "valor invalido: {m}"),
            Erro::ValorInvalido => write!(f, "valor invalido"),
            Erro::ParcelasInvalidas => write!(f, "numero de parcelas invalido"),
            Erro::DiaInvalido => write!(f, "dia invalido"),
            Erro::NomeVazio => write!(f, "nome do cartao nao pode ser vazio"),
            Erro::IdRepetido(id) => write!(f, "id repetido: {id}"),
            Erro::IdInexistente(id) => write!(f, "id inexistente: {id}"),
            Erro::CartaoInexistente(id) => write!(f, "cartao nao encontrado: {id}"),
            Erro::CartaoEmUso(id) => write!(f, "cartao possui lancamentos: {id}"),
            Erro::FaturaVazia => write!(f, "fatura vazia"),
            Erro::FaturaJaPaga => write!(f, "fatura ja paga"),
            Erro::PagamentoAcimaDoRestante => write!(f, "valor maior que o restante da fatura"),
            Erro::FaturaPagaAcimaDoTotal => write!(f, "fatura com pagamento acima do total"),
            Erro::BackupInvalido(m) => write!(f, "backup invalido: {m}"),
            Erro::VersaoDesconhecida(v) => write!(f, "versao de backup desconhecida: {v}"),
        }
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
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Data {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct Visitante;
        impl serde::de::Visitor<'_> for Visitante {
            type Value = Data;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("data no formato AAAA-MM-DD")
            }
            fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<Data, E> {
                v.parse().map_err(E::custom)
            }
        }
        d.deserialize_str(Visitante)
    }
}

impl Serialize for Mes {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Mes {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct Visitante;
        impl serde::de::Visitor<'_> for Visitante {
            type Value = Mes;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("mes no formato AAAA-MM")
            }
            fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<Mes, E> {
                v.parse().map_err(E::custom)
            }
        }
        d.deserialize_str(Visitante)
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
        Estado {
            saldo_inicial: Centavos(0),
            cartoes: Vec::new(),
            entradas: Vec::new(),
            gastos_a_vista: Vec::new(),
            compras_cartao: Vec::new(),
            pagamentos_fatura: Vec::new(),
        }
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

fn bissexto(ano: i32) -> bool {
    (ano % 4 == 0 && ano % 100 != 0) || ano % 400 == 0
}

fn dias_no_mes(ano: i32, mes: u8) -> u8 {
    match mes {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if bissexto(ano) => 29,
        2 => 28,
        _ => 0,
    }
}

impl Data {
    pub fn novo(ano: i32, mes: u8, dia: u8) -> Result<Data, Erro> {
        if !(1..=12).contains(&mes) || dia < 1 || dia > dias_no_mes(ano, mes) {
            return Err(Erro::DataInvalida(format!("{ano:04}-{mes:02}-{dia:02}")));
        }
        Ok(Data { ano, mes, dia })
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
        Mes {
            ano: self.ano,
            mes: self.mes,
        }
    }
}

impl FromStr for Data {
    type Err = Erro;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let partes: Vec<&str> = s.split('-').collect();
        let invalido = || Erro::DataInvalida(s.to_string());
        if partes.len() != 3 || partes[0].len() != 4 || partes[1].len() != 2 || partes[2].len() != 2
        {
            return Err(invalido());
        }
        let ano: i32 = partes[0].parse().map_err(|_| invalido())?;
        let mes: u8 = partes[1].parse().map_err(|_| invalido())?;
        let dia: u8 = partes[2].parse().map_err(|_| invalido())?;
        Data::novo(ano, mes, dia)
    }
}

impl fmt::Display for Data {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.ano, self.mes, self.dia)
    }
}

// ---- Mes ----

impl Mes {
    pub fn novo(ano: i32, mes: u8) -> Result<Mes, Erro> {
        if !(1..=12).contains(&mes) {
            return Err(Erro::MesInvalido(format!("{ano:04}-{mes:02}")));
        }
        Ok(Mes { ano, mes })
    }
    pub fn somar(self, n: i32) -> Mes {
        let total = self.ano * 12 + (self.mes as i32 - 1) + n;
        Mes {
            ano: total.div_euclid(12),
            mes: total.rem_euclid(12) as u8 + 1,
        }
    }
    pub fn ultimo_dia(self) -> u8 {
        dias_no_mes(self.ano, self.mes)
    }
}

impl FromStr for Mes {
    type Err = Erro;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let partes: Vec<&str> = s.split('-').collect();
        let invalido = || Erro::MesInvalido(s.to_string());
        if partes.len() != 2 || partes[0].len() != 4 || partes[1].len() != 2 {
            return Err(invalido());
        }
        let ano: i32 = partes[0].parse().map_err(|_| invalido())?;
        let mes: u8 = partes[1].parse().map_err(|_| invalido())?;
        Mes::novo(ano, mes)
    }
}

impl fmt::Display for Mes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}", self.ano, self.mes)
    }
}

// ---- funções livres ----

pub fn formatar_brl(valor: Centavos) -> String {
    let negativo = valor.0 < 0;
    let absoluto = valor.0.unsigned_abs();
    let reais = absoluto / 100;
    let centavos = absoluto % 100;

    let digitos = reais.to_string();
    let mut com_pontos = String::new();
    for (i, c) in digitos.chars().enumerate() {
        if i > 0 && (digitos.len() - i) % 3 == 0 {
            com_pontos.push('.');
        }
        com_pontos.push(c);
    }

    let sinal = if negativo { "-" } else { "" };
    format!("{sinal}R$ {com_pontos},{centavos:02}")
}

pub fn ler_brl(texto: &str) -> Result<Centavos, Erro> {
    let invalido = || Erro::MoedaInvalida(texto.to_string());
    let mut s = texto.trim();
    if let Some(resto) = s.strip_prefix("R$") {
        s = resto.trim();
    }
    if s.is_empty() || s.contains('-') {
        return Err(invalido());
    }

    let mut partes = s.split(',');
    let inteiro = partes.next().unwrap_or("");
    let decimal = partes.next();
    if partes.next().is_some() {
        return Err(invalido());
    }

    let digitos_inteiros = inteiro.replace('.', "");
    // Formato do inteiro: so digitos, ou grupos de milhar (\d{1,3}(\.\d{3})+).
    if inteiro.is_empty() || !digitos_inteiros.chars().all(|c| c.is_ascii_digit()) {
        return Err(invalido());
    }
    if inteiro.contains('.') {
        let grupos: Vec<&str> = inteiro.split('.').collect();
        let primeiro_ok = (1..=3).contains(&grupos[0].len());
        let resto_ok = grupos[1..]
            .iter()
            .all(|g| g.len() == 3 && g.chars().all(|c| c.is_ascii_digit()));
        if !primeiro_ok || !resto_ok {
            return Err(invalido());
        }
    }

    let centavos_decimais = match decimal {
        None => 0i64,
        Some(d) => {
            if d.is_empty() || d.len() > 2 || !d.chars().all(|c| c.is_ascii_digit()) {
                return Err(invalido());
            }
            let preenchido = format!("{d:0<2}");
            preenchido.parse::<i64>().map_err(|_| invalido())?
        }
    };

    let reais: i64 = digitos_inteiros.parse().map_err(|_| invalido())?;
    let total = reais
        .checked_mul(100)
        .and_then(|v| v.checked_add(centavos_decimais))
        .ok_or_else(invalido)?;
    if total > LIMITE_VALOR {
        return Err(Erro::ValorInvalido);
    }
    Ok(Centavos(total))
}

pub fn dividir_parcelas(total: Centavos, n: u32) -> Result<Vec<Centavos>, Erro> {
    if !(1..=60).contains(&n) {
        return Err(Erro::ParcelasInvalidas);
    }
    if total.0 <= 0 || total.0 > LIMITE_VALOR {
        return Err(Erro::ValorInvalido);
    }
    let base = total.0 / n as i64;
    let resto = total.0 % n as i64;
    Ok((0..n)
        .map(|i| {
            if (i as i64) < resto {
                Centavos(base + 1)
            } else {
                Centavos(base)
            }
        })
        .collect())
}

pub fn data_fechamento(mes: Mes, cartao: &Cartao) -> Data {
    let dia = cartao.dia_fechamento.min(mes.ultimo_dia());
    Data::novo(mes.ano, mes.mes, dia).expect("data de fechamento valida")
}

pub fn data_vencimento(mes: Mes, cartao: &Cartao) -> Data {
    let mes_venc = if cartao.dia_vencimento > cartao.dia_fechamento {
        mes
    } else {
        mes.somar(1)
    };
    let dia = cartao.dia_vencimento.min(mes_venc.ultimo_dia());
    Data::novo(mes_venc.ano, mes_venc.mes, dia).expect("data de vencimento valida")
}

pub fn mes_da_fatura(data_compra: Data, cartao: &Cartao) -> Mes {
    let fechamento = cartao
        .dia_fechamento
        .min(dias_no_mes(data_compra.ano(), data_compra.mes_do_ano()));
    if data_compra.dia() <= fechamento {
        data_compra.mes()
    } else {
        data_compra.mes().somar(1)
    }
}

pub fn mes_fatura_aberta(cartao: &Cartao, hoje: Data) -> Mes {
    mes_da_fatura(hoje, cartao)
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
