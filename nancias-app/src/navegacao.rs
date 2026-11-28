//! Maquina de estados da interface: traduz toques e teclas em trocas de tela,
//! sem egui. `app.rs` so desenha o que a `Sessao` produz.
//!
//! A numeracao do menu segue a ordem natural do uso: o numero e o indice do
//! comando em [`COMANDOS`] (1 lancar entrada, 2 gasto a vista, 3 comprar
//! cartao, 4 pagar fatura, 5 cartoes, 6 backup).

use nancias_core::{Data, Estado};

use crate::formulario::{Formulario, FormularioAberto};
use crate::telas;

/// Destinos alcancaveis a partir da tela inicial.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Comando {
    Inicio,
    LancarEntrada,
    GastoAVista,
    ComprarCartao,
    PagarFatura,
    Cartoes,
    Backup,
}

/// Comandos do menu, na ordem dos numeros 1..=6. `Inicio` fica de fora: e a
/// tela onde o menu aparece, alcancada por `Voltar`.
pub const COMANDOS: [Comando; 6] = [
    Comando::LancarEntrada,
    Comando::GastoAVista,
    Comando::ComprarCartao,
    Comando::PagarFatura,
    Comando::Cartoes,
    Comando::Backup,
];

impl Comando {
    /// Comando do menu para o digito `numero`, se houver.
    pub fn de_numero(numero: u8) -> Option<Comando> {
        match numero {
            1..=6 => Some(COMANDOS[usize::from(numero - 1)]),
            _ => None,
        }
    }

    /// Numero do comando no menu. `Inicio` nao e um item do menu: vale 0.
    pub fn numero(self) -> u8 {
        match self {
            Comando::Inicio => 0,
            Comando::LancarEntrada => 1,
            Comando::GastoAVista => 2,
            Comando::ComprarCartao => 3,
            Comando::PagarFatura => 4,
            Comando::Cartoes => 5,
            Comando::Backup => 6,
        }
    }

    /// Texto do comando, como aparece no menu e nas linhas tocaveis.
    pub fn rotulo(self) -> &'static str {
        match self {
            Comando::Inicio => "inicio",
            Comando::LancarEntrada => "lancar entrada",
            Comando::GastoAVista => "gasto a vista",
            Comando::ComprarCartao => "comprar cartao",
            Comando::PagarFatura => "pagar fatura",
            Comando::Cartoes => "cartoes",
            Comando::Backup => "backup",
        }
    }
}

/// O que o desenho da tela entrega para a `Sessao` interpretar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Acao {
    Digito(u8),
    Ponto,
    Apagar,
    Confirmar,
    Voltar,
    Comando(Comando),
}

/// Tela em que a sessao esta.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Modo {
    Inicio,
    /// Formulario em preenchimento pelo teclado do app.
    Formulario(FormularioAberto),
    /// Comando ainda sem tela propria (cartoes e backup, passos seguintes).
    EmBreve(Comando),
}

/// Estado da interface: o estado do app, a tela atual e a ultima mensagem.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sessao {
    pub estado: Estado,
    pub hoje: Data,
    pub modo: Modo,
    pub mensagem: Option<String>,
}

impl Sessao {
    pub fn novo(estado: Estado, hoje: Data) -> Self {
        Sessao {
            estado,
            hoje,
            modo: Modo::Inicio,
            mensagem: None,
        }
    }

    /// Aplica uma acao. Devolve `true` quando o estado do app mudou e precisa
    /// ser persistido; navegacao e mensagens devolvem `false`.
    pub fn executa(&mut self, acao: Acao) -> bool {
        match acao {
            Acao::Voltar => {
                self.modo = Modo::Inicio;
                self.mensagem = None;
                false
            }
            Acao::Comando(comando) => self.abre(comando),
            Acao::Digito(numero) if self.modo == Modo::Inicio => match Comando::de_numero(numero) {
                Some(comando) => self.abre(comando),
                None => {
                    self.mensagem = Some(format!("opcao invalida: {numero}"));
                    false
                }
            },
            Acao::Digito(_) | Acao::Ponto | Acao::Apagar | Acao::Confirmar => self.teclado(acao),
        }
    }

    /// Leva a acao ao formulario aberto. `true` quando o `Confirmar` do ultimo
    /// campo aplicou a operacao no estado.
    fn teclado(&mut self, acao: Acao) -> bool {
        let Modo::Formulario(formulario) = &mut self.modo else {
            return false;
        };
        self.mensagem = None;
        if !formulario.tecla(acao) {
            return false;
        }
        match formulario.confirma(&self.estado) {
            Ok(novo) => {
                self.estado = novo;
                self.modo = Modo::Inicio;
                true
            }
            Err(erro) => {
                self.mensagem = Some(erro.to_string());
                false
            }
        }
    }

    /// Linhas da tela atual, prontas para desenhar.
    pub fn linhas(&self) -> Vec<String> {
        let mut linhas = match &self.modo {
            Modo::Inicio => telas::inicio(&self.estado, self.hoje),
            Modo::Formulario(formulario) => telas::formulario(&self.estado, formulario),
            Modo::EmBreve(comando) => telas::em_breve(*comando),
        };
        if let Some(mensagem) = &self.mensagem {
            // Logo acima do prompt `> █`, que precisa continuar sendo a ultima.
            let posicao = linhas.len().saturating_sub(1);
            linhas.insert(posicao, format!("! {mensagem}"));
        }
        linhas
    }

    /// `true` quando o campo ativo do formulario e de texto livre (descricao
    /// ou nome), o unico ponto em que o teclado do sistema deve aparecer.
    pub fn pede_teclado_sistema(&self) -> bool {
        match &self.modo {
            Modo::Formulario(formulario) => formulario.atual_pede_teclado_sistema(),
            Modo::Inicio | Modo::EmBreve(_) => false,
        }
    }

    fn abre(&mut self, comando: Comando) -> bool {
        self.mensagem = None;
        self.modo = match comando {
            Comando::Inicio => Modo::Inicio,
            Comando::LancarEntrada => Modo::Formulario(FormularioAberto::novo(Formulario::Entrada)),
            Comando::GastoAVista => Modo::Formulario(FormularioAberto::novo(Formulario::Gasto)),
            Comando::ComprarCartao => Modo::Formulario(FormularioAberto::novo(Formulario::Compra)),
            Comando::PagarFatura => Modo::Formulario(FormularioAberto::novo(Formulario::Pagamento)),
            Comando::Cartoes => Modo::Formulario(FormularioAberto::novo(Formulario::Cartao)),
            outro => Modo::EmBreve(outro),
        };
        false
    }
}
