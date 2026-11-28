//! Maquina de estados da interface: traduz toques e teclas em trocas de tela,
//! sem egui. `app.rs` so desenha o que a `Sessao` produz.
//!
//! A numeracao do menu segue a ordem natural do uso: o numero e o indice do
//! comando em [`COMANDOS`] (1 lancar entrada, 2 gasto a vista, 3 comprar
//! cartao, 4 pagar fatura, 5 cartoes, 6 lancamentos, 7 backup).

use nancias_core::Data;
use nancias_core::Estado;
use nancias_core::exportar_backup;
use nancias_core::importar_backup;

use crate::formulario::{Formulario, FormularioAberto};
use crate::telas::{self, Alvo};

/// Destinos alcancaveis a partir da tela inicial.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Comando {
    Inicio,
    LancarEntrada,
    GastoAVista,
    ComprarCartao,
    PagarFatura,
    Cartoes,
    Lancamentos,
    Backup,
}

/// Comandos do menu, na ordem dos numeros 1..=7. `Inicio` fica de fora: e a
/// tela onde o menu aparece, alcancada por `Voltar`.
pub const COMANDOS: [Comando; 7] = [
    Comando::LancarEntrada,
    Comando::GastoAVista,
    Comando::ComprarCartao,
    Comando::PagarFatura,
    Comando::Cartoes,
    Comando::Lancamentos,
    Comando::Backup,
];

impl Comando {
    /// Comando do menu para o digito `numero`, se houver.
    pub fn de_numero(numero: u8) -> Option<Comando> {
        match numero {
            1..=7 => Some(COMANDOS[usize::from(numero - 1)]),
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
            Comando::Lancamentos => 6,
            Comando::Backup => 7,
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
            Comando::Lancamentos => "lancamentos",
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
    /// Copia o JSON do backup pela area de transferencia do sistema. So a
    /// janela sabe copiar; a sessao ignora e o estado nao muda.
    Copiar,
}

/// Tela em que a sessao esta.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Modo {
    Inicio,
    /// Formulario em preenchimento pelo teclado do app.
    Formulario(FormularioAberto),
    /// Lista de lancamentos e cartoes, com o numero da selecao em digitacao.
    Lista {
        selecao: String,
    },
    /// Confirmacao da remocao do alvo escolhido na lista.
    Confirmar {
        alvo: Alvo,
    },
    /// Backup: na exportacao mostra o JSON do estado; na importacao guarda o
    /// JSON colado em `texto` ate o `Confirmar`.
    Backup {
        texto: String,
        importar: bool,
    },
}

/// Discriminante barato do `Modo`, para decidir o tratamento da acao sem
/// manter um emprestimo de `self.modo` enquanto se chama `&mut self`.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Tela {
    Inicio,
    Formulario,
    Lista,
    Confirmar,
    Backup,
}

impl Tela {
    fn de(modo: &Modo) -> Tela {
        match modo {
            Modo::Inicio => Tela::Inicio,
            Modo::Formulario(_) => Tela::Formulario,
            Modo::Lista { .. } => Tela::Lista,
            Modo::Confirmar { .. } => Tela::Confirmar,
            Modo::Backup { .. } => Tela::Backup,
        }
    }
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
        if acao == Acao::Voltar {
            self.modo = Modo::Inicio;
            self.mensagem = None;
            return false;
        }
        // Copiar so acontece na janela; aqui nao ha estado a mudar.
        if acao == Acao::Copiar {
            return false;
        }
        // O enum e publico e o teclado so produz 0..=9; um digito fora disso
        // nao pode virar caractere-lixo nem estourar `b'0' + d`.
        if let Acao::Digito(d) = acao
            && d > 9
        {
            self.mensagem = Some(format!("opcao invalida: {d}"));
            return false;
        }
        let tela = Tela::de(&self.modo);
        match tela {
            Tela::Inicio => match acao {
                Acao::Comando(comando) => self.abre(comando),
                Acao::Digito(numero) => match Comando::de_numero(numero) {
                    Some(comando) => self.abre(comando),
                    None => {
                        self.mensagem = Some(format!("opcao invalida: {numero}"));
                        false
                    }
                },
                _ => false,
            },
            // Fora do Inicio o titulo `> comando` e so decoracao: um toque
            // nele nao pode reabrir o comando vazio e descartar o digitado.
            Tela::Lista => self.lista(acao),
            Tela::Confirmar => self.confirma_remocao(acao),
            Tela::Formulario => self.teclado(acao),
            Tela::Backup => self.backup(acao),
        }
    }

    /// Digitos formam o numero do alvo; `Confirmar` abre a confirmacao; `Ponto`
    /// e `Apagar` editam o buffer.
    fn lista(&mut self, acao: Acao) -> bool {
        let Modo::Lista { selecao } = &mut self.modo else {
            return false;
        };
        match acao {
            Acao::Digito(d) => selecao.push(char::from(b'0' + d)),
            Acao::Apagar => {
                selecao.pop();
            }
            Acao::Confirmar => {
                let alvos = telas::selecionaveis(&self.estado);
                let numero: usize = match selecao.parse() {
                    Ok(n) => n,
                    Err(_) => {
                        self.mensagem = Some("informe o numero do item".to_string());
                        return false;
                    }
                };
                // A lista e numerada a partir de 1: `0` nunca aponta para um item.
                let indice = match numero.checked_sub(1) {
                    Some(indice) => indice,
                    None => {
                        self.mensagem = Some(format!("item inexistente: {numero}"));
                        return false;
                    }
                };
                match alvos.get(indice) {
                    Some(alvo) => {
                        self.modo = Modo::Confirmar { alvo: alvo.clone() };
                        self.mensagem = None;
                    }
                    None => {
                        self.mensagem = Some(format!("item inexistente: {numero}"));
                    }
                }
            }
            _ => {}
        }
        false
    }

    /// `Confirmar` remove o alvo e volta ao inicio; qualquer outra tecla
    /// cancela e volta a lista de selecao. `Voltar` nem chega aqui: `executa`
    /// o intercepta para todas as telas.
    fn confirma_remocao(&mut self, acao: Acao) -> bool {
        let Modo::Confirmar { alvo } = &self.modo else {
            return false;
        };
        if acao != Acao::Confirmar {
            self.modo = Modo::Lista {
                selecao: String::new(),
            };
            self.mensagem = None;
            return false;
        }
        let resultado = match alvo {
            Alvo::Lancamento(item) => self.estado.remover_lancamento(item.tipo, &item.id),
            Alvo::Cartao { id, .. } => self.estado.remover_cartao(id),
        };
        match resultado {
            Ok(novo) => {
                self.estado = novo;
                self.modo = Modo::Inicio;
                self.mensagem = None;
                true
            }
            Err(erro) => {
                self.mensagem = Some(erro.to_string());
                false
            }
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

    /// `Digito(2)` vira modo importacao (buffer vazio); fora dela `Digito(1)`
    /// volta a exportar. Na importacao o teclado edita o proprio buffer, como
    /// no campo de texto do formulario. `Confirmar` troca o estado e devolve
    /// `true` para persistir; erro vira `mensagem` sem tocar no estado.
    fn backup(&mut self, acao: Acao) -> bool {
        let Modo::Backup { texto, importar } = &mut self.modo else {
            return false;
        };
        match acao {
            Acao::Digito(2) if !*importar => {
                *importar = true;
                texto.clear();
                self.mensagem = None;
            }
            Acao::Digito(1) if *importar => {
                *importar = false;
                *texto = exportar_backup(&self.estado);
                self.mensagem = None;
            }
            Acao::Confirmar if *importar => match importar_backup(texto) {
                Ok(novo) => {
                    self.estado = novo;
                    self.modo = Modo::Inicio;
                    self.mensagem = None;
                    return true;
                }
                Err(erro) => {
                    self.mensagem = Some(erro.to_string());
                }
            },
            _ => {}
        }
        false
    }

    /// Linhas da tela atual, prontas para desenhar.
    pub fn linhas(&self) -> Vec<String> {
        let mut linhas = match &self.modo {
            Modo::Inicio => telas::inicio(&self.estado, self.hoje),
            Modo::Formulario(formulario) => telas::formulario(&self.estado, formulario),
            Modo::Lista { selecao } => telas::lista(&self.estado, selecao),
            Modo::Confirmar { alvo } => telas::confirmar_remocao(alvo),
            Modo::Backup { texto, importar } => telas::backup(texto, *importar),
        };
        if let Some(mensagem) = &self.mensagem {
            // Logo acima do prompt `> █`, que precisa continuar sendo a ultima.
            let posicao = linhas.len().saturating_sub(1);
            linhas.insert(posicao, format!("! {mensagem}"));
        }
        linhas
    }

    /// `true` quando a tela precisa do teclado do sistema: o campo ativo do
    /// formulario e de texto livre (descricao ou nome) ou a importacao de
    /// backup aguarda o JSON colado.
    pub fn pede_teclado_sistema(&self) -> bool {
        match &self.modo {
            Modo::Formulario(formulario) => formulario.atual_pede_teclado_sistema(),
            Modo::Backup { importar, .. } => *importar,
            _ => false,
        }
    }

    /// `true` quando o teclado numerico desenhado pelo app deve mostrar os
    /// digitos. Com o teclado do sistema ativo ele ficaria brigando pelo
    /// espaco da tela, entao so as teclas de navegacao aparecem.
    pub fn aceita_teclado(&self) -> bool {
        !self.pede_teclado_sistema()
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
            Comando::Lancamentos => Modo::Lista {
                selecao: String::new(),
            },
            Comando::Backup => Modo::Backup {
                texto: exportar_backup(&self.estado),
                importar: false,
            },
        };
        false
    }
}
