//! Conversao de segundos Unix em data, com valores conhecidos e extremos.

use nancias_app::relogio::{data_do_timestamp, hoje_utc};
use nancias_core::{Data, Erro};

fn data(ano: i32, mes: u8, dia: u8) -> Data {
    Data::novo(ano, mes, dia).unwrap()
}

#[test]
fn epoca_em_segundos_arredonda_para_o_mesmo_dia() {
    assert_eq!(data_do_timestamp(0), data(1970, 1, 1));
    assert_eq!(data_do_timestamp(86_399), data(1970, 1, 1));
}

#[test]
fn virada_do_dia_acontece_em_86400_segundos() {
    assert_eq!(data_do_timestamp(86_400), data(1970, 1, 2));
    assert_eq!(data_do_timestamp(172_800), data(1970, 1, 3));
}

#[test]
fn ano_2000_e_bissexto_do_seculo() {
    assert_eq!(data_do_timestamp(946_684_800), data(2000, 1, 1));
    assert_eq!(data_do_timestamp(951_868_800), data(2000, 3, 1));
}

#[test]
fn ano_2100_nao_e_bissexto_e_fevereiro_tem_28_dias() {
    // Seculo nao dividivel por 400: 2100-02-28 comeca em 4107456000 e o dia
    // seguinte ja e 1 de marco (4107542400), sem 29 de fevereiro no meio.
    assert_eq!(data_do_timestamp(4_107_456_000), data(2100, 2, 28));
    assert_eq!(data_do_timestamp(4_107_542_400), data(2100, 3, 1));
    assert_eq!(data_do_timestamp(4_107_456_000 - 86_400), data(2100, 2, 27));
}

#[test]
fn vinte_e_nove_de_fevereiro_de_2024() {
    assert_eq!(data_do_timestamp(1_709_164_800), data(2024, 2, 29));
}

#[test]
fn segundos_negativos_voltam_antes_de_1970() {
    assert_eq!(data_do_timestamp(-86_400), data(1969, 12, 31));
}

#[test]
fn extremos_saturam_sem_entrar_em_panico() {
    assert_eq!(data_do_timestamp(i64::MAX), data(9999, 12, 31));
    assert_eq!(data_do_timestamp(i64::MIN), data(1, 1, 1));
}

#[test]
fn display_de_cada_resultado_reparseia() {
    let casos = [
        0,
        86_400,
        946_684_800,
        951_868_800,
        1_709_164_800,
        -86_400,
        i64::MAX,
        i64::MIN,
    ];
    for segundos in casos {
        let data = data_do_timestamp(segundos);
        let texto = data.to_string();
        let lida: Data = texto.parse().unwrap();
        assert_eq!(lida, data, "{segundos}");
    }
}

#[test]
fn hoje_utc_devolve_uma_data_valida() {
    let hoje = hoje_utc();
    let texto = hoje.to_string();
    let lida: Result<Data, Erro> = texto.parse();
    assert_eq!(lida.unwrap(), hoje);
}
