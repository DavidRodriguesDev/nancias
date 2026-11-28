//! Formularios de lancamento: campos preenchidos pelo teclado do app e
//! resolvidos em operacoes do core so no `Confirmar`.
//!
//! O buffer de cada campo e uma `String` de digitos. `data` guarda 8 digitos
//! (`AAAAMMDD`), `valor` digitos com `,`, `parcela`/`dia` digitos soltos,
//! `cartao` o numero da linha escolhida e `descricao`/`nome` texto livre.
//! Nada e validado ao digitar: so o `Confirmar` chama `Data::novo`, `ler_brl`
//! e por ai vai, para uma tecla errada nunca perder o que ja foi digitado.

use nancias_core::{
    Cartao, Centavos, CompraCartao, Data, Entrada, Erro, Estado, GastoAVista, Mes, formatar_brl,
    ler_brl,
};

/// Formularios abertos pelo menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Formulario {
    Entrada,
    Gasto,
    Compra,
    Pagamento,
    Cartao,
}

impl Formulario {
    /// Campos na ordem de preenchimento.
    pub fn campos(self) -> &'static [Campo] {
        match self {
            Formulario::Entrada | Formulario::Gasto => {
                &[Campo::Data, Campo::Valor, Campo::Descricao]
            }
            Formulario::Compra => &[
                Campo::Cartao,
                Campo::Data,
                Campo::Valor,
                Campo::Parcelas,
                Campo::Descricao,
            ],
            Formulario::Pagamento => &[Campo::Cartao, Campo::MesFatura, Campo::Data, Campo::Valor],
            Formulario::Cartao => &[
                Campo::Nome,
                Campo::Limite,
                Campo::DiaFechamento,
                Campo::DiaVencimento,
            ],
        }
    }

    pub fn titulo(self) -> &'static str {
        match self {
            Formulario::Entrada => "lancar entrada",
            Formulario::Gasto => "gasto a vista",
            Formulario::Compra => "comprar cartao",
            Formulario::Pagamento => "pagar fatura",
            Formulario::Cartao => "novo cartao",
        }
    }
}

/// Nome de um campo dentro do formulario.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Campo {
    Data,
    Valor,
    Descricao,
    Cartao,
    Parcelas,
    MesFatura,
    Nome,
    Limite,
    DiaFechamento,
    DiaVencimento,
}

/// Um formulario em preenchimento.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormularioAberto {
    pub formulario: Formulario,
    pub campo: usize,
    pub valores: Vec<String>,
}

impl FormularioAberto {
    pub fn novo(formulario: Formulario) -> Self {
        let n = formulario.campos().len();
        FormularioAberto {
            formulario,
            campo: 0,
            valores: vec![String::new(); n],
        }
    }

    /// Campo ativo.
    pub fn atual(&self) -> Campo {
        self.formulario.campos()[self.campo]
    }

    pub fn valor_atual(&self) -> &str {
        &self.valores[self.campo]
    }

    /// `true` quando o campo ativo usa o teclado do sistema.
    pub fn atual_pede_teclado_sistema(&self) -> bool {
        matches!(self.atual(), Campo::Descricao | Campo::Nome)
    }

    /// Aplica uma tecla. Teclas de texto no campo de texto vao por `digita`.
    pub fn tecla(&mut self, acao: crate::navegacao::Acao) -> bool {
        use crate::navegacao::Acao;
        match acao {
            // `Acao` e publico: um digito fora de 0..=9 nao pode virar
            // caractere-lixo nem estourar `b'0' + d`.
            Acao::Digito(d) if d <= 9 && !self.atual_pede_teclado_sistema() => {
                self.valores[self.campo].push(char::from(b'0' + d));
                false
            }
            Acao::Ponto if !self.atual_pede_teclado_sistema() => {
                if !self.valores[self.campo].contains(',') {
                    self.valores[self.campo].push(',');
                }
                false
            }
            Acao::Apagar => {
                self.valores[self.campo].pop();
                false
            }
            Acao::Confirmar => {
                if self.campo + 1 < self.valores.len() {
                    self.campo += 1;
                    false
                } else {
                    true
                }
            }
            _ => false,
        }
    }

    /// Previa do campo ativo: `= R$ 120,00`, `= 2026-11-15`, `= 2026-11`
    /// quando o buffer ja resolve, ou `! <motivo>` quando ainda nao resolve.
    pub fn previa(&self) -> String {
        let resultado = match self.atual() {
            Campo::Data => self.data().map(|d| d.to_string()),
            Campo::MesFatura => self.mes_fatura().map(|m| m.to_string()),
            Campo::Valor | Campo::Limite => self.valor_do(self.atual()).map(formatar_brl),
            Campo::Parcelas => self.parcelas().map(|n| format!("{n}x")),
            Campo::DiaFechamento | Campo::DiaVencimento => {
                self.dia(self.atual()).map(|d| format!("dia {d}"))
            }
            Campo::Cartao => {
                let bruto = self.campo(Campo::Cartao).trim();
                // A lista e numerada a partir de 1: `0` e sempre invalido.
                match bruto.parse::<usize>() {
                    Ok(numero) if numero >= 1 => Ok(format!("#{numero}")),
                    _ => Err(Erro::CartaoInexistente(bruto.to_string())),
                }
            }
            Campo::Descricao | Campo::Nome => Ok(self.campo(self.atual()).to_string()),
        };
        match resultado {
            Ok(pronto) => format!("= {pronto}"),
            Err(erro) => format!("! {erro}"),
        }
    }

    /// Aplica texto digitado no campo de texto (descricao ou nome).
    pub fn digita(&mut self, texto: &str) {
        if self.atual_pede_teclado_sistema() {
            self.valores[self.campo] = texto.to_string();
        }
    }

    fn campo(&self, alvo: Campo) -> &str {
        let indice = self
            .formulario
            .campos()
            .iter()
            .position(|c| *c == alvo)
            .expect("campo do proprio formulario");
        &self.valores[indice]
    }

    /// Resolve o buffer e aplica a operacao no estado, devolvendo o novo.
    pub fn confirma(&self, estado: &Estado) -> Result<Estado, Erro> {
        match self.formulario {
            Formulario::Entrada => estado.adicionar_entrada(Entrada {
                id: ids::proximo(estado, "e"),
                data: self.data()?,
                valor: self.valor()?,
                descricao: self.campo(Campo::Descricao).to_string(),
            }),
            Formulario::Gasto => estado.adicionar_gasto_a_vista(GastoAVista {
                id: ids::proximo(estado, "g"),
                data: self.data()?,
                valor: self.valor()?,
                descricao: self.campo(Campo::Descricao).to_string(),
            }),
            Formulario::Compra => {
                let cartao_id = self.cartao_id_do(estado)?;
                estado.adicionar_compra_cartao(CompraCartao {
                    id: ids::proximo(estado, "c"),
                    cartao_id,
                    data: self.data()?,
                    valor_total: self.valor()?,
                    parcelas: self.parcelas()?,
                    descricao: self.campo(Campo::Descricao).to_string(),
                })
            }
            Formulario::Pagamento => {
                let cartao_id = self.cartao_id_do(estado)?;
                let mes = self.mes_fatura()?;
                let valor = if self.campo(Campo::Valor).trim().is_empty() {
                    None
                } else {
                    Some(self.valor()?)
                };
                estado.pagar_fatura(
                    &ids::proximo(estado, "p"),
                    &cartao_id,
                    mes,
                    self.data()?,
                    valor,
                )
            }
            Formulario::Cartao => {
                let nome = self.campo(Campo::Nome).trim().to_string();
                let id = if nome.is_empty() {
                    String::new()
                } else {
                    format!("cartao-{}", slug(&nome))
                };
                estado.adicionar_cartao(Cartao {
                    id,
                    nome,
                    limite: self.valor_do(Campo::Limite)?,
                    dia_fechamento: self.dia(Campo::DiaFechamento)?,
                    dia_vencimento: self.dia(Campo::DiaVencimento)?,
                })
            }
        }
    }

    fn data(&self) -> Result<Data, Erro> {
        let bruto = self.campo(Campo::Data);
        let digitos: String = bruto.chars().filter(|c| c.is_ascii_digit()).collect();
        if digitos.len() != 8 {
            return Err(Erro::DataInvalida(bruto.to_string()));
        }
        let ano: i32 = digitos[0..4]
            .parse()
            .map_err(|_| Erro::DataInvalida(bruto.to_string()))?;
        let mes: u8 = digitos[4..6]
            .parse()
            .map_err(|_| Erro::DataInvalida(bruto.to_string()))?;
        let dia: u8 = digitos[6..8]
            .parse()
            .map_err(|_| Erro::DataInvalida(bruto.to_string()))?;
        Data::novo(ano, mes, dia)
    }

    fn mes_fatura(&self) -> Result<Mes, Erro> {
        let bruto = self.campo(Campo::MesFatura);
        let digitos: String = bruto.chars().filter(|c| c.is_ascii_digit()).collect();
        if digitos.len() != 6 {
            return Err(Erro::MesInvalido(bruto.to_string()));
        }
        let ano: i32 = digitos[0..4]
            .parse()
            .map_err(|_| Erro::MesInvalido(bruto.to_string()))?;
        let mes: u8 = digitos[4..6]
            .parse()
            .map_err(|_| Erro::MesInvalido(bruto.to_string()))?;
        Mes::novo(ano, mes)
    }

    fn valor(&self) -> Result<Centavos, Erro> {
        self.valor_do(Campo::Valor)
    }

    fn valor_do(&self, campo: Campo) -> Result<Centavos, Erro> {
        ler_brl(self.campo(campo))
    }

    fn parcelas(&self) -> Result<u32, Erro> {
        let bruto = self.campo(Campo::Parcelas);
        let parcelas: u32 = bruto.parse().map_err(|_| Erro::ParcelasInvalidas)?;
        if !(1..=60).contains(&parcelas) {
            return Err(Erro::ParcelasInvalidas);
        }
        Ok(parcelas)
    }

    fn dia(&self, campo: Campo) -> Result<u8, Erro> {
        let bruto = self.campo(campo);
        let dia: u8 = bruto.parse().map_err(|_| Erro::DiaInvalido)?;
        if !(1..=31).contains(&dia) {
            return Err(Erro::DiaInvalido);
        }
        Ok(dia)
    }

    /// Id do cartao escolhido pelo numero da lista, ou o id digitado quando
    /// o estado ainda nao tem cartoes.
    fn cartao_id_do(&self, estado: &Estado) -> Result<String, Erro> {
        let bruto = self.campo(Campo::Cartao).trim();
        if bruto.is_empty() {
            return Err(Erro::CartaoInexistente(bruto.to_string()));
        }
        if estado.cartoes.is_empty() {
            return Ok(bruto.to_string());
        }
        let numero: usize = bruto
            .parse()
            .map_err(|_| Erro::CartaoInexistente(bruto.to_string()))?;
        // A lista e numerada a partir de 1: `0` nunca aponta para um cartao.
        let indice = numero
            .checked_sub(1)
            .ok_or_else(|| Erro::CartaoInexistente(bruto.to_string()))?;
        estado
            .cartoes
            .get(indice)
            .map(|c| c.id.clone())
            .ok_or_else(|| Erro::CartaoInexistente(bruto.to_string()))
    }
}

/// Rotulo PT-BR de um campo.
pub fn rotulo_de(campo: Campo) -> &'static str {
    match campo {
        Campo::Data => "data",
        Campo::Valor => "valor",
        Campo::Descricao => "descricao",
        Campo::Cartao => "cartao",
        Campo::Parcelas => "parcelas",
        Campo::MesFatura => "mes da fatura",
        Campo::Nome => "nome",
        Campo::Limite => "limite",
        Campo::DiaFechamento => "dia de fechamento",
        Campo::DiaVencimento => "dia de vencimento",
    }
}

mod ids {
    //! Geracao de ids no app: `e1`, `g1`, `c1`, `p1` por serie.

    use nancias_core::Estado;

    /// Proximo id da serie: maior numero usado com o prefixo, mais um.
    pub fn proximo(estado: &Estado, prefixo: &str) -> String {
        let maior = estado
            .entradas
            .iter()
            .map(|x| x.id.as_str())
            .chain(estado.gastos_a_vista.iter().map(|x| x.id.as_str()))
            .chain(estado.compras_cartao.iter().map(|x| x.id.as_str()))
            .chain(estado.pagamentos_fatura.iter().map(|x| x.id.as_str()))
            .filter_map(|id| id.strip_prefix(prefixo))
            .filter_map(|n| n.parse::<u64>().ok())
            .max()
            .unwrap_or(0);
        format!("{prefixo}{}", maior + 1)
    }
}

fn slug(nome: &str) -> String {
    nome.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect()
}
