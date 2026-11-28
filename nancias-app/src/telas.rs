//! Telas do Nancias como texto puro, sem egui, para poder testar sem janela.

use nancias_core::{Data, Estado, formatar_brl};

use crate::formulario::{Campo, FormularioAberto};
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

/// Tela de um formulario: todos os campos do quadro, o ativo com o cursor `█`
/// ao fim, e a previa resolvida do campo ativo (`= ...` ou `! ...`).
pub fn formulario(estado: &Estado, aberto: &FormularioAberto) -> Vec<String> {
    let mut saida = vec![format!("> {}", aberto.formulario.titulo()), String::new()];

    let campos = aberto.formulario.campos();
    let rotulos: Vec<&str> = campos
        .iter()
        .copied()
        .map(crate::formulario::rotulo_de)
        .collect();
    let largura = rotulos.iter().map(|r| r.chars().count()).max().unwrap_or(0);

    let mut linhas = Vec::with_capacity(campos.len());
    for (indice, rotulo) in rotulos.iter().enumerate() {
        let valor = if indice == aberto.campo {
            format!("{}█", aberto.valores[indice])
        } else {
            aberto.valores[indice].clone()
        };
        linhas.push(format!("{rotulo:<largura$}  {valor}"));
    }

    let interno = linhas.iter().map(|l| l.chars().count()).max().unwrap_or(0);
    let borda = "─".repeat(interno);
    saida.push(format!("┌{borda}┐"));
    for linha in &linhas {
        saida.push(format!("│ {linha} │"));
    }
    saida.push(format!("└{borda}┘"));

    // O campo `cartao` recebe o numero da linha; a lista vem logo abaixo.
    if campos.contains(&Campo::Cartao) {
        saida.push(String::new());
        if estado.cartoes.is_empty() {
            saida.push("sem cartoes cadastrados".to_string());
        } else {
            for (indice, cartao) in estado.cartoes.iter().enumerate() {
                saida.push(format!("{} {}", indice + 1, cartao.nome));
            }
        }
    }

    if !aberto.valor_atual().is_empty() {
        saida.push(String::new());
        saida.push(aberto.previa());
    }

    saida.push(String::new());
    saida.push("OK avanca, CANCELAR descarta".to_string());
    saida.push(PROMPT.to_string());
    saida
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
