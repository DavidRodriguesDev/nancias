//! Interface do Nancias. A logica das telas fica em `telas`, sem egui, para
//! poder ser testada sem janela. O binario so desenha as linhas produzidas.

pub mod app;
pub mod armazenamento;
pub mod formulario;
pub mod navegacao;
pub mod relogio;
pub mod telas;

/// Entrada exigida pelo android-activity no `.so` empacotado pelo cargo-apk2.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: android_activity::AndroidApp) {
    // O diretorio interno precisa ser lido antes de mover o `app` para as
    // opcoes do eframe. Sem ele, cai no diretorio temporario.
    let dir = app.internal_data_path().unwrap_or_else(std::env::temp_dir);
    let opcoes = eframe::NativeOptions {
        android_app: Some(app),
        ..crate::app::opcoes()
    };
    // Sem `eprintln!`: no Android a saida padrao nao chega ao logcat e a
    // activity fecharia sem deixar rastro. Deixar o Result propagar faz o
    // unwind gerar um tombstone visivel em `adb logcat`.
    if let Err(erro) = crate::app::executar(opcoes, dir) {
        panic!("falha ao abrir a janela: {erro}");
    }
}

use nancias_core::{
    Cartao, Centavos, CompraCartao, Data, Entrada, Estado, GastoAVista, Mes, PagamentoFatura,
};

/// Data fixa usada pela tela de exemplo (nada no app le o relogio).
pub fn hoje_exemplo() -> Data {
    data(2026, 11, 28)
}

/// Estado de exemplo para abrir a janela com numeros variados.
pub fn estado_exemplo() -> Estado {
    Estado {
        saldo_inicial: Centavos(800_000),
        cartoes: vec![
            Cartao {
                id: "nu".into(),
                nome: "Nubank".into(),
                limite: Centavos(500_000),
                dia_fechamento: 20,
                dia_vencimento: 28,
            },
            Cartao {
                id: "itau".into(),
                nome: "Itau".into(),
                limite: Centavos(300_000),
                dia_fechamento: 25,
                dia_vencimento: 5,
            },
        ],
        entradas: vec![Entrada {
            id: "e1".into(),
            data: data(2026, 11, 5),
            valor: Centavos(1_200_000),
            descricao: "salario".into(),
        }],
        gastos_a_vista: vec![
            GastoAVista {
                id: "g1".into(),
                data: data(2026, 11, 7),
                valor: Centavos(25_000),
                descricao: "mercado".into(),
            },
            GastoAVista {
                id: "g2".into(),
                data: data(2026, 11, 20),
                valor: Centavos(12_000),
                descricao: "farmacia".into(),
            },
        ],
        compras_cartao: vec![
            CompraCartao {
                id: "c1".into(),
                cartao_id: "nu".into(),
                data: data(2026, 11, 10),
                valor_total: Centavos(90_000),
                parcelas: 1,
                descricao: "mercado".into(),
            },
            CompraCartao {
                id: "c2".into(),
                cartao_id: "nu".into(),
                data: data(2026, 11, 22),
                valor_total: Centavos(120_000),
                parcelas: 3,
                descricao: "geladeira".into(),
            },
            CompraCartao {
                id: "c3".into(),
                cartao_id: "itau".into(),
                data: data(2026, 10, 15),
                valor_total: Centavos(60_000),
                parcelas: 2,
                descricao: "curso".into(),
            },
        ],
        pagamentos_fatura: vec![PagamentoFatura {
            id: "p1".into(),
            cartao_id: "nu".into(),
            mes_fatura: Mes::novo(2026, 11).expect("mes de exemplo valido"),
            data: data(2026, 11, 28),
            valor: Centavos(30_000),
        }],
    }
}

fn data(ano: i32, mes: u8, dia: u8) -> Data {
    Data::novo(ano, mes, dia).expect("data de exemplo valida")
}
