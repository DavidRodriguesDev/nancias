//! Núcleo de lógica do Nancias (Rust). Lógica pura, sem UI, sem relógio.
//!
//! Dinheiro em centavos (`i64`). Datas e meses são valores validados na
//! construção. O estado nunca é alterado no lugar: toda operação recebe
//! `&self` e devolve um novo `Estado`.

use serde::{Deserialize, Serialize};
use std::collections::HashSet;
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
        if !(0..=9999).contains(&ano)
            || !(1..=12).contains(&mes)
            || dia < 1
            || dia > dias_no_mes(ano, mes)
        {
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
        if !(0..=9999).contains(&ano) || !(1..=12).contains(&mes) {
            return Err(Erro::MesInvalido(format!("{ano:04}-{mes:02}")));
        }
        Ok(Mes { ano, mes })
    }
    pub fn somar(self, n: i32) -> Mes {
        let total = (self.ano as i64) * 12 + (self.mes as i64 - 1) + n as i64;
        // Satura em 0000-01..=9999-12 para nunca sair do intervalo que
        // `Mes::novo` aceita (o retorno nao tem Result).
        let total = total.clamp(0, 9999 * 12 + 11);
        Mes {
            ano: total.div_euclid(12) as i32,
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
        if i > 0 && (digitos.len() - i).is_multiple_of(3) {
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
    let dia = cartao.dia_fechamento.clamp(1, mes.ultimo_dia());
    Data::novo(mes.ano, mes.mes, dia).expect("data de fechamento valida")
}

pub fn data_vencimento(mes: Mes, cartao: &Cartao) -> Data {
    let mes_venc = if cartao.dia_vencimento > cartao.dia_fechamento {
        mes
    } else {
        mes.somar(1)
    };
    let dia = cartao.dia_vencimento.clamp(1, mes_venc.ultimo_dia());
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

// ---- backup ----

fn campo_backup<'a>(
    obj: &'a serde_json::Map<String, serde_json::Value>,
    nome: &str,
) -> Result<&'a serde_json::Value, Erro> {
    obj.get(nome)
        .ok_or_else(|| Erro::BackupInvalido(format!("campo {nome} faltando")))
}

fn lista_backup<'a>(
    obj: &'a serde_json::Map<String, serde_json::Value>,
    nome: &str,
) -> Result<&'a Vec<serde_json::Value>, Erro> {
    campo_backup(obj, nome)?
        .as_array()
        .ok_or_else(|| Erro::BackupInvalido(format!("campo {nome} deve ser uma lista")))
}

fn objeto_item<'a>(
    item: &'a serde_json::Value,
    entidade: &str,
) -> Result<&'a serde_json::Map<String, serde_json::Value>, Erro> {
    item.as_object()
        .ok_or_else(|| Erro::BackupInvalido(format!("{entidade} invalido")))
}

fn texto_backup(
    obj: &serde_json::Map<String, serde_json::Value>,
    nome: &str,
) -> Result<String, Erro> {
    let texto = campo_backup(obj, nome)?
        .as_str()
        .ok_or_else(|| Erro::BackupInvalido(format!("campo {nome} invalido")))?;
    if texto.is_empty() {
        return Err(Erro::BackupInvalido(format!("campo {nome} invalido")));
    }
    Ok(texto.to_string())
}

fn descricao_backup(
    obj: &serde_json::Map<String, serde_json::Value>,
    nome: &str,
) -> Result<String, Erro> {
    match obj.get(nome) {
        None | Some(serde_json::Value::Null) => Ok(String::new()),
        Some(serde_json::Value::String(s)) => Ok(s.clone()),
        Some(_) => Err(Erro::BackupInvalido(format!("campo {nome} invalido"))),
    }
}

fn inteiro_backup(
    obj: &serde_json::Map<String, serde_json::Value>,
    nome: &str,
) -> Result<i64, Erro> {
    campo_backup(obj, nome)?
        .as_i64()
        .ok_or_else(|| Erro::BackupInvalido(format!("campo {nome} invalido")))
}

fn valor_backup(
    obj: &serde_json::Map<String, serde_json::Value>,
    nome: &str,
    minimo: i64,
) -> Result<Centavos, Erro> {
    let n = inteiro_backup(obj, nome)?;
    if n < minimo || n > LIMITE_VALOR {
        return Err(Erro::ValorInvalido);
    }
    Ok(Centavos(n))
}

fn dia_backup(obj: &serde_json::Map<String, serde_json::Value>, nome: &str) -> Result<u8, Erro> {
    let n = inteiro_backup(obj, nome)?;
    if !(1..=31).contains(&n) {
        return Err(Erro::DiaInvalido);
    }
    Ok(n as u8)
}

fn data_backup(obj: &serde_json::Map<String, serde_json::Value>, nome: &str) -> Result<Data, Erro> {
    campo_backup(obj, nome)?
        .as_str()
        .ok_or_else(|| Erro::BackupInvalido(format!("campo {nome} invalido")))?
        .parse()
}

fn mes_backup(obj: &serde_json::Map<String, serde_json::Value>, nome: &str) -> Result<Mes, Erro> {
    campo_backup(obj, nome)?
        .as_str()
        .ok_or_else(|| Erro::BackupInvalido(format!("campo {nome} invalido")))?
        .parse()
}

fn id_unico(vistos: &mut HashSet<String>, id: String) -> Result<String, Erro> {
    if !vistos.insert(id.clone()) {
        return Err(Erro::IdRepetido(id));
    }
    Ok(id)
}

fn versao_do_backup(valor: &serde_json::Value) -> Result<u32, Erro> {
    let n = valor
        .as_u64()
        .ok_or_else(|| Erro::BackupInvalido("versao invalida".into()))?;
    u32::try_from(n).map_err(|_| Erro::BackupInvalido("versao invalida".into()))
}

pub fn exportar_backup(estado: &Estado) -> String {
    serde_json::json!({ "versao": 1, "estado": estado }).to_string()
}

pub fn importar_backup(texto: &str) -> Result<Estado, Erro> {
    let dados: serde_json::Value = serde_json::from_str(texto)
        .map_err(|e| Erro::BackupInvalido(format!("JSON quebrado: {e}")))?;
    let raiz = dados
        .as_object()
        .ok_or_else(|| Erro::BackupInvalido("backup invalido".into()))?;

    let versao = versao_do_backup(campo_backup(raiz, "versao")?)?;
    if versao != 1 {
        return Err(Erro::VersaoDesconhecida(versao));
    }

    let estado = campo_backup(raiz, "estado")?
        .as_object()
        .ok_or_else(|| Erro::BackupInvalido("campo estado invalido".into()))?;

    let saldo_inicial = {
        let n = inteiro_backup(estado, "saldoInicial")?;
        if n > LIMITE_VALOR {
            return Err(Erro::ValorInvalido);
        }
        Centavos(n)
    };

    let mut cartoes = Vec::new();
    let mut ids = HashSet::new();
    for item in lista_backup(estado, "cartoes")? {
        let obj = objeto_item(item, "cartao")?;
        let id = id_unico(&mut ids, texto_backup(obj, "id")?)?;
        let nome = texto_backup(obj, "nome")?;
        let limite = valor_backup(obj, "limite", 0)?;
        let dia_fechamento = dia_backup(obj, "diaFechamento")?;
        let dia_vencimento = dia_backup(obj, "diaVencimento")?;
        cartoes.push(Cartao {
            id,
            nome,
            limite,
            dia_fechamento,
            dia_vencimento,
        });
    }
    let cartoes_ids: HashSet<&str> = cartoes.iter().map(|c| c.id.as_str()).collect();

    let mut entradas = Vec::new();
    let mut ids = HashSet::new();
    for item in lista_backup(estado, "entradas")? {
        let obj = objeto_item(item, "entrada")?;
        let id = id_unico(&mut ids, texto_backup(obj, "id")?)?;
        let data = data_backup(obj, "data")?;
        let valor = valor_backup(obj, "valor", 1)?;
        let descricao = descricao_backup(obj, "descricao")?;
        entradas.push(Entrada {
            id,
            data,
            valor,
            descricao,
        });
    }

    let mut gastos_a_vista = Vec::new();
    let mut ids = HashSet::new();
    for item in lista_backup(estado, "gastosAVista")? {
        let obj = objeto_item(item, "gasto")?;
        let id = id_unico(&mut ids, texto_backup(obj, "id")?)?;
        let data = data_backup(obj, "data")?;
        let valor = valor_backup(obj, "valor", 1)?;
        let descricao = descricao_backup(obj, "descricao")?;
        gastos_a_vista.push(GastoAVista {
            id,
            data,
            valor,
            descricao,
        });
    }

    let mut compras_cartao = Vec::new();
    let mut ids = HashSet::new();
    for item in lista_backup(estado, "comprasCartao")? {
        let obj = objeto_item(item, "compra")?;
        let id = id_unico(&mut ids, texto_backup(obj, "id")?)?;
        let cartao_id = texto_backup(obj, "cartaoId")?;
        if !cartoes_ids.contains(cartao_id.as_str()) {
            return Err(Erro::CartaoInexistente(cartao_id));
        }
        let data = data_backup(obj, "data")?;
        let valor_total = valor_backup(obj, "valorTotal", 1)?;
        let parcelas = {
            let n = inteiro_backup(obj, "parcelas")?;
            if !(1..=60).contains(&n) {
                return Err(Erro::ParcelasInvalidas);
            }
            n as u32
        };
        let descricao = descricao_backup(obj, "descricao")?;
        compras_cartao.push(CompraCartao {
            id,
            cartao_id,
            data,
            valor_total,
            parcelas,
            descricao,
        });
    }

    let mut pagamentos_fatura = Vec::new();
    let mut ids = HashSet::new();
    for item in lista_backup(estado, "pagamentosFatura")? {
        let obj = objeto_item(item, "pagamento")?;
        let id = id_unico(&mut ids, texto_backup(obj, "id")?)?;
        let cartao_id = texto_backup(obj, "cartaoId")?;
        if !cartoes_ids.contains(cartao_id.as_str()) {
            return Err(Erro::CartaoInexistente(cartao_id));
        }
        let mes_fatura = mes_backup(obj, "mesFatura")?;
        let data = data_backup(obj, "data")?;
        let valor = valor_backup(obj, "valor", 1)?;
        pagamentos_fatura.push(PagamentoFatura {
            id,
            cartao_id,
            mes_fatura,
            data,
            valor,
        });
    }

    let estado = Estado {
        saldo_inicial,
        cartoes,
        entradas,
        gastos_a_vista,
        compras_cartao,
        pagamentos_fatura,
    };

    for pagamento in &estado.pagamentos_fatura {
        let pago = estado.pago_da_fatura(&pagamento.cartao_id, pagamento.mes_fatura)?;
        let total = estado.total_da_fatura(&pagamento.cartao_id, pagamento.mes_fatura)?;
        if pago.0 > total.0 {
            return Err(Erro::FaturaPagaAcimaDoTotal);
        }
    }

    Ok(estado)
}

// ---- métodos de Estado ----

fn diferenca_em_meses(de: Mes, para: Mes) -> i64 {
    (para.ano as i64 - de.ano as i64) * 12 + (para.mes as i64 - de.mes as i64)
}

fn valor_valido(valor: Centavos) -> Result<Centavos, Erro> {
    if valor.0 <= 0 || valor.0 > LIMITE_VALOR {
        return Err(Erro::ValorInvalido);
    }
    Ok(valor)
}

impl Estado {
    fn achar_cartao(&self, id: &str) -> Result<&Cartao, Erro> {
        self.cartoes
            .iter()
            .find(|c| c.id == id)
            .ok_or_else(|| Erro::CartaoInexistente(id.to_string()))
    }

    fn meses_com_movimento(&self, cartao_id: &str) -> Result<Vec<Mes>, Erro> {
        let cartao = self.achar_cartao(cartao_id)?;
        let mut meses = Vec::new();
        for compra in self
            .compras_cartao
            .iter()
            .filter(|c| c.cartao_id == cartao_id)
        {
            let inicio = mes_da_fatura(compra.data, cartao);
            for k in 0..compra.parcelas {
                meses.push(inicio.somar(k as i32));
            }
        }
        for pagamento in self
            .pagamentos_fatura
            .iter()
            .filter(|p| p.cartao_id == cartao_id)
        {
            meses.push(pagamento.mes_fatura);
        }
        meses.sort();
        meses.dedup();
        Ok(meses)
    }

    fn substituir_cartao(&self, cartao: Cartao) -> Estado {
        let mut novo = self.clone();
        for atual in novo.cartoes.iter_mut() {
            if atual.id == cartao.id {
                *atual = cartao.clone();
            }
        }
        novo
    }

    fn substituir_entrada(&self, e: Entrada) -> Estado {
        let mut novo = self.clone();
        for atual in novo.entradas.iter_mut() {
            if atual.id == e.id {
                *atual = e.clone();
            }
        }
        novo
    }

    fn substituir_gasto(&self, g: GastoAVista) -> Estado {
        let mut novo = self.clone();
        for atual in novo.gastos_a_vista.iter_mut() {
            if atual.id == g.id {
                *atual = g.clone();
            }
        }
        novo
    }

    fn substituir_compra(&self, c: CompraCartao) -> Estado {
        let mut novo = self.clone();
        for atual in novo.compras_cartao.iter_mut() {
            if atual.id == c.id {
                *atual = c.clone();
            }
        }
        novo
    }

    fn substituir_pagamento(&self, p: PagamentoFatura) -> Estado {
        let mut novo = self.clone();
        for atual in novo.pagamentos_fatura.iter_mut() {
            if atual.id == p.id {
                *atual = p.clone();
            }
        }
        novo
    }

    pub fn novo(saldo_inicial: Centavos) -> Estado {
        Estado {
            saldo_inicial,
            ..Estado::default()
        }
    }

    // consultas
    pub fn itens_da_fatura(&self, cartao_id: &str, mes: Mes) -> Result<Vec<ItemFatura>, Erro> {
        let cartao = self.achar_cartao(cartao_id)?;
        let mut itens = Vec::new();
        for compra in self
            .compras_cartao
            .iter()
            .filter(|c| c.cartao_id == cartao_id)
        {
            let inicio = mes_da_fatura(compra.data, cartao);
            let indice = diferenca_em_meses(inicio, mes);
            if indice < 0 || indice >= compra.parcelas as i64 {
                continue;
            }
            let valores = dividir_parcelas(compra.valor_total, compra.parcelas)?;
            itens.push(ItemFatura {
                compra_id: compra.id.clone(),
                descricao: compra.descricao.clone(),
                data: compra.data,
                parcela: indice as u32 + 1,
                total_parcelas: compra.parcelas,
                valor: valores[indice as usize],
            });
        }
        itens.sort_by(|a, b| (a.data, &a.compra_id).cmp(&(b.data, &b.compra_id)));
        Ok(itens)
    }

    pub fn total_da_fatura(&self, cartao_id: &str, mes: Mes) -> Result<Centavos, Erro> {
        let itens = self.itens_da_fatura(cartao_id, mes)?;
        Ok(Centavos(itens.iter().map(|i| i.valor.0).sum()))
    }

    pub fn pago_da_fatura(&self, cartao_id: &str, mes: Mes) -> Result<Centavos, Erro> {
        Ok(Centavos(self.soma_pagamentos(cartao_id, mes, None)))
    }

    fn soma_pagamentos(&self, cartao_id: &str, mes: Mes, ignorar: Option<&str>) -> i64 {
        self.pagamentos_fatura
            .iter()
            .filter(|p| p.cartao_id == cartao_id && p.mes_fatura == mes)
            .filter(|p| Some(p.id.as_str()) != ignorar)
            .map(|p| p.valor.0)
            .sum()
    }

    pub fn restante_da_fatura(&self, cartao_id: &str, mes: Mes) -> Result<Centavos, Erro> {
        let total = self.total_da_fatura(cartao_id, mes)?;
        let pago = self.pago_da_fatura(cartao_id, mes)?;
        Ok(Centavos(total.0 - pago.0))
    }

    pub fn status_da_fatura(
        &self,
        cartao_id: &str,
        mes: Mes,
        hoje: Data,
    ) -> Result<StatusFatura, Erro> {
        let cartao = self.achar_cartao(cartao_id)?;
        let total = self.total_da_fatura(cartao_id, mes)?;
        if total.0 == 0 {
            return Ok(StatusFatura::Vazia);
        }
        let restante = self.restante_da_fatura(cartao_id, mes)?;
        if restante.0 == 0 {
            return Ok(StatusFatura::Paga);
        }
        if hoje > data_fechamento(mes, cartao) {
            Ok(StatusFatura::Fechada)
        } else {
            Ok(StatusFatura::Aberta)
        }
    }

    pub fn faturas_pendentes(&self, cartao_id: &str, hoje: Data) -> Result<Vec<Mes>, Erro> {
        let cartao = self.achar_cartao(cartao_id)?;
        let mes_aberta = mes_fatura_aberta(cartao, hoje);
        let mut pendentes = Vec::new();
        for mes in self.meses_com_movimento(cartao_id)? {
            if mes > mes_aberta {
                continue;
            }
            if self.restante_da_fatura(cartao_id, mes)?.0 > 0 {
                pendentes.push(mes);
            }
        }
        Ok(pendentes)
    }

    pub fn situacao_da_compra(&self, compra_id: &str) -> Result<SituacaoCompra, Erro> {
        let compra = self
            .compras_cartao
            .iter()
            .find(|c| c.id == compra_id)
            .ok_or_else(|| Erro::IdInexistente(compra_id.to_string()))?;
        let cartao = self.achar_cartao(&compra.cartao_id)?;
        let valores = dividir_parcelas(compra.valor_total, compra.parcelas)?;
        let inicio = mes_da_fatura(compra.data, cartao);
        let mut faltam = 0u32;
        let mut valor_restante = 0i64;
        for k in 0..compra.parcelas {
            let mes = inicio.somar(k as i32);
            if self.restante_da_fatura(&compra.cartao_id, mes)?.0 > 0 {
                faltam += 1;
                valor_restante += valores[k as usize].0;
            }
        }
        let parcela_atual = if faltam == 0 {
            compra.parcelas
        } else {
            compra.parcelas - faltam + 1
        };
        Ok(SituacaoCompra {
            total_parcelas: compra.parcelas,
            parcela_atual,
            faltam,
            valor_restante: Centavos(valor_restante),
        })
    }

    pub fn resumo(&self, hoje: Data) -> Resumo {
        let na_conta = self.saldo_inicial.0 + self.entradas.iter().map(|e| e.valor.0).sum::<i64>()
            - self.gastos_a_vista.iter().map(|g| g.valor.0).sum::<i64>()
            - self
                .pagamentos_fatura
                .iter()
                .map(|p| p.valor.0)
                .sum::<i64>();

        let mut cartoes = Vec::new();
        let mut faturas_pendentes_total = 0i64;
        let mut comprometido_futuro = 0i64;

        for cartao in &self.cartoes {
            let mes_aberta = mes_fatura_aberta(cartao, hoje);
            let mut limite_usado = 0i64;
            let mut pendente_total = 0i64;
            let mut futuro_do_cartao = 0i64;

            // O cartao vem do proprio estado, entao as consultas nao falham.
            for mes in self
                .meses_com_movimento(&cartao.id)
                .expect("cartao do proprio estado")
            {
                let restante = self
                    .restante_da_fatura(&cartao.id, mes)
                    .expect("cartao do proprio estado")
                    .0;
                limite_usado += restante;
                if restante == 0 {
                    continue;
                }
                if mes <= mes_aberta {
                    pendente_total += restante;
                } else {
                    futuro_do_cartao += restante;
                }
            }

            let pendentes = self
                .faturas_pendentes(&cartao.id, hoje)
                .expect("cartao do proprio estado")
                .into_iter()
                .map(|mes| PendenteResumo {
                    mes_fatura: mes,
                    total: self
                        .total_da_fatura(&cartao.id, mes)
                        .expect("cartao do proprio estado"),
                    restante: self
                        .restante_da_fatura(&cartao.id, mes)
                        .expect("cartao do proprio estado"),
                    status: self
                        .status_da_fatura(&cartao.id, mes, hoje)
                        .expect("cartao do proprio estado"),
                    vencimento: data_vencimento(mes, cartao),
                })
                .collect();

            faturas_pendentes_total += pendente_total;
            comprometido_futuro += futuro_do_cartao;
            cartoes.push(ResumoCartao {
                cartao_id: cartao.id.clone(),
                nome: cartao.nome.clone(),
                limite: cartao.limite,
                limite_usado: Centavos(limite_usado),
                limite_disponivel: Centavos(cartao.limite.0 - limite_usado),
                pendente_total: Centavos(pendente_total),
                comprometido_futuro: Centavos(futuro_do_cartao),
                pendentes,
            });
        }

        Resumo {
            na_conta: Centavos(na_conta),
            faturas_pendentes_total: Centavos(faturas_pendentes_total),
            livre: Centavos(na_conta - faturas_pendentes_total),
            comprometido_futuro: Centavos(comprometido_futuro),
            cartoes,
        }
    }

    // operações
    pub fn definir_saldo_inicial(&self, valor: Centavos) -> Estado {
        Estado {
            saldo_inicial: valor,
            ..self.clone()
        }
    }

    pub fn adicionar_cartao(&self, cartao: Cartao) -> Result<Estado, Erro> {
        if self.cartoes.iter().any(|c| c.id == cartao.id) {
            return Err(Erro::IdRepetido(cartao.id));
        }
        validar_cartao(&cartao)?;
        let mut novo = self.clone();
        novo.cartoes.push(cartao);
        Ok(novo)
    }

    pub fn editar_cartao(&self, cartao: Cartao) -> Result<Estado, Erro> {
        self.achar_cartao(&cartao.id)?;
        validar_cartao(&cartao)?;
        Ok(self.substituir_cartao(cartao))
    }

    pub fn remover_cartao(&self, id: &str) -> Result<Estado, Erro> {
        self.achar_cartao(id)?;
        let tem_compras = self.compras_cartao.iter().any(|c| c.cartao_id == id);
        let tem_pagamentos = self.pagamentos_fatura.iter().any(|p| p.cartao_id == id);
        if tem_compras || tem_pagamentos {
            return Err(Erro::CartaoEmUso(id.to_string()));
        }
        let mut novo = self.clone();
        novo.cartoes.retain(|c| c.id != id);
        Ok(novo)
    }

    pub fn adicionar_entrada(&self, e: Entrada) -> Result<Estado, Erro> {
        if self.entradas.iter().any(|x| x.id == e.id) {
            return Err(Erro::IdRepetido(e.id));
        }
        valor_valido(e.valor)?;
        let mut novo = self.clone();
        novo.entradas.push(e);
        Ok(novo)
    }

    pub fn editar_entrada(&self, e: Entrada) -> Result<Estado, Erro> {
        if !self.entradas.iter().any(|x| x.id == e.id) {
            return Err(Erro::IdInexistente(e.id));
        }
        valor_valido(e.valor)?;
        Ok(self.substituir_entrada(e))
    }

    pub fn adicionar_gasto_a_vista(&self, g: GastoAVista) -> Result<Estado, Erro> {
        if self.gastos_a_vista.iter().any(|x| x.id == g.id) {
            return Err(Erro::IdRepetido(g.id));
        }
        valor_valido(g.valor)?;
        let mut novo = self.clone();
        novo.gastos_a_vista.push(g);
        Ok(novo)
    }

    pub fn editar_gasto_a_vista(&self, g: GastoAVista) -> Result<Estado, Erro> {
        if !self.gastos_a_vista.iter().any(|x| x.id == g.id) {
            return Err(Erro::IdInexistente(g.id));
        }
        valor_valido(g.valor)?;
        Ok(self.substituir_gasto(g))
    }

    pub fn adicionar_compra_cartao(&self, c: CompraCartao) -> Result<Estado, Erro> {
        if self.compras_cartao.iter().any(|x| x.id == c.id) {
            return Err(Erro::IdRepetido(c.id));
        }
        self.achar_cartao(&c.cartao_id)?;
        valor_valido(c.valor_total)?;
        if !(1..=60).contains(&c.parcelas) {
            return Err(Erro::ParcelasInvalidas);
        }
        let mut novo = self.clone();
        novo.compras_cartao.push(c);
        Ok(novo)
    }

    pub fn editar_compra_cartao(&self, c: CompraCartao) -> Result<Estado, Erro> {
        let atual = self
            .compras_cartao
            .iter()
            .find(|x| x.id == c.id)
            .ok_or_else(|| Erro::IdInexistente(c.id.clone()))?;
        let cartao_antigo = atual.cartao_id.clone();
        self.achar_cartao(&c.cartao_id)?;
        valor_valido(c.valor_total)?;
        if !(1..=60).contains(&c.parcelas) {
            return Err(Erro::ParcelasInvalidas);
        }
        let novo = self.substituir_compra(c.clone());
        // A edicao nao pode deixar fatura com pagamento acima do novo total,
        // nem no cartao de origem nem no de destino.
        for cartao_id in [cartao_antigo, c.cartao_id.clone()] {
            let mut meses: Vec<Mes> = self
                .pagamentos_fatura
                .iter()
                .filter(|p| p.cartao_id == cartao_id)
                .map(|p| p.mes_fatura)
                .collect();
            meses.sort();
            meses.dedup();
            for mes in meses {
                let pago = self.pago_da_fatura(&cartao_id, mes)?.0;
                let total_antes = self.total_da_fatura(&cartao_id, mes)?.0;
                let total_depois = novo.total_da_fatura(&cartao_id, mes)?.0;
                if pago > total_depois && pago <= total_antes {
                    return Err(Erro::FaturaPagaAcimaDoTotal);
                }
            }
        }
        Ok(novo)
    }

    pub fn pagar_fatura(
        &self,
        id: &str,
        cartao_id: &str,
        mes_fatura: Mes,
        data: Data,
        valor: Option<Centavos>,
    ) -> Result<Estado, Erro> {
        if self.pagamentos_fatura.iter().any(|p| p.id == id) {
            return Err(Erro::IdRepetido(id.to_string()));
        }
        self.achar_cartao(cartao_id)?;
        let total = self.total_da_fatura(cartao_id, mes_fatura)?;
        if total.0 == 0 {
            return Err(Erro::FaturaVazia);
        }
        let restante = self.restante_da_fatura(cartao_id, mes_fatura)?;
        if restante.0 == 0 {
            return Err(Erro::FaturaJaPaga);
        }
        let valor = valor.unwrap_or(restante);
        valor_valido(valor)?;
        if valor > restante {
            return Err(Erro::PagamentoAcimaDoRestante);
        }
        let mut novo = self.clone();
        novo.pagamentos_fatura.push(PagamentoFatura {
            id: id.to_string(),
            cartao_id: cartao_id.to_string(),
            mes_fatura,
            data,
            valor,
        });
        Ok(novo)
    }

    pub fn editar_pagamento(&self, p: PagamentoFatura) -> Result<Estado, Erro> {
        if !self.pagamentos_fatura.iter().any(|x| x.id == p.id) {
            return Err(Erro::IdInexistente(p.id));
        }
        valor_valido(p.valor)?;
        let total = self.total_da_fatura(&p.cartao_id, p.mes_fatura)?;
        if total.0 == 0 {
            return Err(Erro::FaturaVazia);
        }
        let pago_sem_este = self.soma_pagamentos(&p.cartao_id, p.mes_fatura, Some(&p.id));
        if p.valor.0 > total.0 - pago_sem_este {
            return Err(Erro::PagamentoAcimaDoRestante);
        }
        Ok(self.substituir_pagamento(p))
    }

    pub fn remover_lancamento(&self, tipo: TipoLancamento, id: &str) -> Result<Estado, Erro> {
        match tipo {
            TipoLancamento::Entrada => {
                if !self.entradas.iter().any(|x| x.id == id) {
                    return Err(Erro::IdInexistente(id.to_string()));
                }
                let mut novo = self.clone();
                novo.entradas.retain(|x| x.id != id);
                Ok(novo)
            }
            TipoLancamento::AVista => {
                if !self.gastos_a_vista.iter().any(|x| x.id == id) {
                    return Err(Erro::IdInexistente(id.to_string()));
                }
                let mut novo = self.clone();
                novo.gastos_a_vista.retain(|x| x.id != id);
                Ok(novo)
            }
            TipoLancamento::Compra => {
                let compra = self
                    .compras_cartao
                    .iter()
                    .find(|x| x.id == id)
                    .ok_or_else(|| Erro::IdInexistente(id.to_string()))?;
                let cartao_id = compra.cartao_id.clone();
                let mut novo = self.clone();
                novo.compras_cartao.retain(|x| x.id != id);

                let mut meses: Vec<Mes> = self
                    .pagamentos_fatura
                    .iter()
                    .filter(|p| p.cartao_id == cartao_id)
                    .map(|p| p.mes_fatura)
                    .collect();
                meses.sort();
                meses.dedup();
                for mes in meses {
                    let pago = self.pago_da_fatura(&cartao_id, mes)?.0;
                    let total_depois = novo.total_da_fatura(&cartao_id, mes)?.0;
                    if pago > total_depois {
                        return Err(Erro::FaturaPagaAcimaDoTotal);
                    }
                }
                Ok(novo)
            }
            TipoLancamento::Pagamento => {
                if !self.pagamentos_fatura.iter().any(|x| x.id == id) {
                    return Err(Erro::IdInexistente(id.to_string()));
                }
                let mut novo = self.clone();
                novo.pagamentos_fatura.retain(|x| x.id != id);
                Ok(novo)
            }
        }
    }
}

fn validar_cartao(cartao: &Cartao) -> Result<(), Erro> {
    if cartao.nome.trim().is_empty() {
        return Err(Erro::NomeVazio);
    }
    if cartao.limite.0 < 0 || cartao.limite.0 > LIMITE_VALOR {
        return Err(Erro::ValorInvalido);
    }
    if !(1..=31).contains(&cartao.dia_fechamento) || !(1..=31).contains(&cartao.dia_vencimento) {
        return Err(Erro::DiaInvalido);
    }
    Ok(())
}
