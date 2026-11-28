//! Telas do Nancias como texto puro, sem egui, para poder testar sem janela.

use nancias_core::{Data, Estado, formatar_brl};

const LARGURA_ROTULO_MIN: usize = 8;
const LARGURA_VALOR_MIN: usize = 10;

/// Linhas da tela inicial: um quadro com `na conta`, `faturas`, `livre` e uma
/// linha por cartao (limite disponivel). Todas as linhas tem a mesma largura.
pub fn inicio(estado: &Estado, hoje: Data) -> Vec<String> {
    let resumo = estado.resumo(hoje);

    let mut linhas = vec![
        (
            "na conta".to_string(),
            formatar_brl(resumo.na_conta),
        ),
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
