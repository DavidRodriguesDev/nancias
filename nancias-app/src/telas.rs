//! Telas do Nancias como texto puro, sem egui, para poder testar sem janela.

use nancias_core::{Data, Estado, formatar_brl};

use crate::navegacao::{COMANDOS, Comando};

const LARGURA_ROTULO_MIN: usize = 8;
const LARGURA_VALOR_MIN: usize = 10;

/// Linhas da tela inicial: o quadro com `na conta`, `faturas`, `livre` e uma
/// linha por cartao, as linhas `> comando` tocaveis, o menu numerado e o
/// prompt com cursor `█` como ultima linha.
pub fn inicio(estado: &Estado, hoje: Data) -> Vec<String> {
    let mut saida = quadro_resumo(estado, hoje);

    saida.push(String::new());
    for comando in COMANDOS {
        saida.push(format!("> {}", comando.rotulo()));
    }

    saida.push(String::new());
    for comando in COMANDOS {
        saida.push(format!("{} {}", comando.numero(), comando.rotulo()));
    }

    saida.push(String::new());
    saida.push(PROMPT.to_string());
    saida
}

/// Linha do prompt, com o cursor no fim. Sempre a ultima da tela.
pub const PROMPT: &str = "> █";

/// Tela provisoria de um comando ainda sem formulario.
pub fn em_breve(comando: Comando) -> Vec<String> {
    vec![
        format!("> {}", comando.rotulo()),
        String::new(),
        "em construcao".to_string(),
        String::new(),
        PROMPT.to_string(),
    ]
}

/// Quadro do resumo: bordas e uma linha por cartao, todas da mesma largura.
fn quadro_resumo(estado: &Estado, hoje: Data) -> Vec<String> {
    let resumo = estado.resumo(hoje);

    let mut linhas = vec![
        ("na conta".to_string(), formatar_brl(resumo.na_conta)),
        (
            "faturas".to_string(),
            formatar_brl(resumo.faturas_pendentes_total),
        ),
        ("livre".to_string(), formatar_brl(resumo.livre)),
    ];
    for cartao in &resumo.cartoes {
        linhas.push((cartao.nome.clone(), formatar_brl(cartao.limite_disponivel)));
    }

    let largura_rotulo = linhas
        .iter()
        .map(|(rotulo, _)| rotulo.chars().count())
        .max()
        .unwrap_or(0)
        .max(LARGURA_ROTULO_MIN);
    let largura_valor = linhas
        .iter()
        .map(|(_, valor)| valor.chars().count())
        .max()
        .unwrap_or(0)
        .max(LARGURA_VALOR_MIN);

    // "│ " + rotulo + "  " + valor + " │"
    let interno = largura_rotulo + largura_valor + 4;
    let borda = "─".repeat(interno);

    let mut saida = Vec::with_capacity(linhas.len() + 2);
    saida.push(format!("┌{borda}┐"));
    for (rotulo, valor) in linhas {
        saida.push(format!(
            "│ {rotulo:<largura_rotulo$}  {valor:>largura_valor$} │"
        ));
    }
    saida.push(format!("└{borda}┘"));
    saida
}
