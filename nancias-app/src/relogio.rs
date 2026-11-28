//! Relogio minimo em UTC, sem dependencia nova.
//!
//! `nancias-core` nunca le o relogio: `hoje` entra como parametro. Este modulo
//! existe so para o app descobrir que dia e hoje, e isola a conta de data em
//! uma funcao pura (`data_do_timestamp`) testavel com segundos conhecidos.

use nancias_core::Data;

const SEGUNDOS_POR_DIA: i64 = 86_400;

/// Data de hoje em UTC. Fora do intervalo aceito por `Data`, satura.
pub fn hoje_utc() -> Data {
    let segundos = match std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
    {
        Ok(depois) => i64::try_from(depois.as_secs()).unwrap_or(i64::MAX),
        // Relogio antes de 1970: nao acontece na pratica, mas nao pode entrar
        // em panico se acontecer.
        Err(antes) => -i64::try_from(antes.duration().as_secs()).unwrap_or(i64::MAX),
    };
    data_do_timestamp(segundos)
}

/// Converte segundos desde 1970-01-01T00:00:00Z em `Data` (UTC).
///
/// Algoritmo "civil from days" de Howard Hinnant, so com `i64`. O resultado
/// satura em 0001-01-01 e 9999-12-31, o intervalo que `Data::novo` aceita.
pub fn data_do_timestamp(segundos: i64) -> Data {
    let dias = segundos.div_euclid(SEGUNDOS_POR_DIA);
    let (ano, mes, dia) = civil_from_days(dias);
    let (ano, mes, dia) = if ano < 1 {
        (1, 1, 1)
    } else if ano > 9999 {
        (9999, 12, 31)
    } else {
        (ano, mes, dia)
    };
    Data::novo(ano as i32, mes, dia).expect("data saturada sempre valida")
}

/// Dias desde 1970-01-01 -> (ano, mes, dia) do calendario gregoriano proleptico.
fn civil_from_days(dias: i64) -> (i64, u8, u8) {
    let z = dias + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097; // 0..=146096
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365; // 0..=399
    let ano = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // 0..=365
    let mp = (5 * doy + 2) / 153; // 0..=11, marco = 0
    let dia = doy - (153 * mp + 2) / 5 + 1; // 1..=31
    let mes = if mp < 10 { mp + 3 } else { mp - 9 }; // 1..=12
    let ano = ano + i64::from(mes <= 2);
    (ano, mes as u8, dia as u8)
}
