//! Telas do Nancias como texto puro, sem egui, para poder testar sem janela.

use nancias_core::{Centavos, Data, Estado, TipoLancamento, formatar_brl};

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

/// Tela de backup: na exportacao mostra o JSON do estado para copiar; na
/// importacao mostra o buffer onde o usuario cola um backup.
pub fn backup(texto: &str, importar: bool) -> Vec<String> {
    let mut saida = vec![format!("> {}", Comando::Backup.rotulo()), String::new()];
    if importar {
        saida.push("cole o JSON do backup e confirme:".to_string());
    } else {
        saida.push("copie o JSON abaixo para guardar um backup:".to_string());
    }
    saida.push(String::new());
    saida.push(texto.to_string());
    saida.push(String::new());
    // Sem numero inicial: o teclado desta tela e o indicador de modo, nao uma
    // linha tocavel do menu do Inicio.
    if importar {
        saida.push("tecle 1 para voltar a exportar, OK importa, CANCELAR sai".to_string());
    } else {
        saida.push("tecle 2 para importar um backup, CANCELAR sai".to_string());
    }
    saida.push(PROMPT.to_string());
    saida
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

    // Todas as linhas do corpo devem ter a mesma largura: a maior e a do campo
    // ativo (com o cursor), entao os demais sao preenchidos ate ela.
    let largura_conteudo = linhas.iter().map(|l| l.chars().count()).max().unwrap_or(0);
    let mut linhas: Vec<String> = linhas
        .into_iter()
        .map(|linha| format!("{linha:<largura_conteudo$}"))
        .collect();

    // "│ " + conteudo + " │": a borda cobre o conteudo mais os dois espacos.
    let interno = largura_conteudo + 2;
    let borda = "─".repeat(interno);
    saida.push(format!("┌{borda}┐"));
    for linha in linhas.drain(..) {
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

/// Um lancamento ja rotulado para a tela de lancamentos.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ItemLista {
    pub tipo: TipoLancamento,
    pub id: String,
    pub data: Data,
    pub valor: Centavos,
    pub descricao: String,
}

/// O que a tela de lancamentos pode remover: um lancamento ou um cartao.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Alvo {
    Lancamento(ItemLista),
    Cartao { id: String, nome: String },
}

/// Rotulo PT-BR curto de um tipo de lancamento.
pub fn rotulo_tipo(tipo: TipoLancamento) -> &'static str {
    match tipo {
        TipoLancamento::Entrada => "entrada",
        TipoLancamento::AVista => "a vista",
        TipoLancamento::Compra => "cartao",
        TipoLancamento::Pagamento => "pagamento",
    }
}

/// Todos os lancamentos do estado, na ordem das colecoes do core.
pub fn itens(estado: &Estado) -> Vec<ItemLista> {
    let mut itens = Vec::new();
    for e in &estado.entradas {
        itens.push(ItemLista {
            tipo: TipoLancamento::Entrada,
            id: e.id.clone(),
            data: e.data,
            valor: e.valor,
            descricao: e.descricao.clone(),
        });
    }
    for g in &estado.gastos_a_vista {
        itens.push(ItemLista {
            tipo: TipoLancamento::AVista,
            id: g.id.clone(),
            data: g.data,
            valor: g.valor,
            descricao: g.descricao.clone(),
        });
    }
    for c in &estado.compras_cartao {
        itens.push(ItemLista {
            tipo: TipoLancamento::Compra,
            id: c.id.clone(),
            data: c.data,
            valor: c.valor_total,
            descricao: c.descricao.clone(),
        });
    }
    for p in &estado.pagamentos_fatura {
        itens.push(ItemLista {
            tipo: TipoLancamento::Pagamento,
            id: p.id.clone(),
            data: p.data,
            valor: p.valor,
            descricao: format!("fatura {}", p.mes_fatura),
        });
    }
    itens
}

/// Alvos numerados da tela de lancamentos: primeiro os lancamentos, depois
/// os cartoes, na mesma ordem em que aparecem.
pub fn selecionaveis(estado: &Estado) -> Vec<Alvo> {
    let mut alvos: Vec<Alvo> = itens(estado).into_iter().map(Alvo::Lancamento).collect();
    for cartao in &estado.cartoes {
        alvos.push(Alvo::Cartao {
            id: cartao.id.clone(),
            nome: cartao.nome.clone(),
        });
    }
    alvos
}

/// Tela de lancamentos: o numero de cada item, a data, o valor e a descricao,
/// os cartoes logo abaixo e o buffer da selecao em curso.
pub fn lista(estado: &Estado, selecao: &str) -> Vec<String> {
    let mut saida = vec![
        format!("> {}", Comando::Lancamentos.rotulo()),
        String::new(),
    ];

    let itens = itens(estado);
    if itens.is_empty() {
        saida.push("sem lancamentos".to_string());
    } else {
        let largura_numero = itens.len().to_string().len();
        let largura_valor = itens
            .iter()
            .map(|i| formatar_brl(i.valor).chars().count())
            .max()
            .unwrap_or(0);
        for (indice, item) in itens.iter().enumerate() {
            saida.push(format!(
                "{:>largura_numero$} {} {:>largura_valor$} {} {}",
                indice + 1,
                item.data,
                formatar_brl(item.valor),
                rotulo_tipo(item.tipo),
                item.descricao,
            ));
        }
    }

    if !estado.cartoes.is_empty() {
        saida.push(String::new());
        saida.push("cartoes".to_string());
        let largura_numero = (itens.len() + estado.cartoes.len()).to_string().len();
        for (indice, cartao) in estado.cartoes.iter().enumerate() {
            saida.push(format!(
                "{:>largura_numero$} {}",
                itens.len() + indice + 1,
                cartao.nome
            ));
        }
    }

    if !selecao.is_empty() {
        saida.push(String::new());
        saida.push(format!("selecionado: {selecao}"));
    }

    saida.push(String::new());
    saida.push("numero + OK remove, CANCELAR sai".to_string());
    saida.push(PROMPT.to_string());
    saida
}

/// Linhas da confirmacao de remocao de um alvo.
pub fn confirmar_remocao(alvo: &Alvo) -> Vec<String> {
    let descricao = match alvo {
        Alvo::Lancamento(item) if !item.descricao.trim().is_empty() => item.descricao.clone(),
        Alvo::Lancamento(item) => format!("{} de {}", rotulo_tipo(item.tipo), item.data),
        Alvo::Cartao { nome, .. } => format!("cartao {nome}"),
    };
    vec![
        "> remover".to_string(),
        String::new(),
        format!("remover {descricao}? (OK / CANCELAR)"),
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
