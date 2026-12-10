use serde::{Deserialize, Serialize};

use crate::generator::GeneratedGame;
use crate::heuristics::{HeuristicConfig, build_lotofacil_pipeline, build_mega_sena_pipeline};
use crate::model::{Lotofacil, MegaSena};

pub const MEGA_DESDOBRAMENTO_MIN: usize = 7;
pub const MEGA_DESDOBRAMENTO_MAX: usize = 15;
pub const LF_DESDOBRAMENTO_MIN: usize = 16;
pub const LF_DESDOBRAMENTO_MAX: usize = 20;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DesdobramentoOutput {
    pub total_combinacoes: usize,
    pub total_aprovadas: usize,
    pub jogos: Vec<GeneratedGame>,
}

fn validate_pool(numeros: &[u8], min_len: usize, max_len: usize, max_val: u8) -> Result<Vec<u8>, String> {
    if numeros.len() < min_len || numeros.len() > max_len {
        return Err(format!(
            "Selecione entre {min_len} e {max_len} números (recebido {}).",
            numeros.len()
        ));
    }
    let mut sorted = numeros.to_vec();
    sorted.sort_unstable();
    for i in 0..sorted.len() {
        let n = sorted[i];
        if n < 1 || n > max_val {
            return Err(format!("Número fora do intervalo (1-{max_val}): {n}"));
        }
        if i > 0 && sorted[i] == sorted[i - 1] {
            return Err(format!("Número duplicado no desdobramento: {n}"));
        }
    }
    Ok(sorted)
}

fn for_each_combination<F: FnMut(&[u8])>(pool: &[u8], k: usize, mut callback: F) {
    let n = pool.len();
    let mut idx: Vec<usize> = (0..k).collect();
    let mut buf = vec![0u8; k];

    loop {
        for (slot, &i) in idx.iter().enumerate() {
            buf[slot] = pool[i];
        }
        callback(&buf);

        let mut pos = k;
        while pos > 0 {
            pos -= 1;
            if idx[pos] != pos + n - k {
                break;
            }
            if pos == 0 {
                return;
            }
        }
        if idx[pos] == pos + n - k {
            return;
        }
        idx[pos] += 1;
        for j in (pos + 1)..k {
            idx[j] = idx[j - 1] + 1;
        }
    }
}

pub fn desdobrar_mega_sena(
    historico: &[MegaSena],
    numeros: &[u8],
    filtrar: bool,
    configs: Option<&[HeuristicConfig]>,
) -> Result<DesdobramentoOutput, String> {
    let pool = validate_pool(numeros, MEGA_DESDOBRAMENTO_MIN, MEGA_DESDOBRAMENTO_MAX, 60)?;
    let pipeline = if filtrar {
        Some(build_mega_sena_pipeline(historico, configs))
    } else {
        None
    };

    let mut total_combinacoes = 0usize;
    let mut jogos = Vec::new();

    for_each_combination(&pool, 6, |combo| {
        total_combinacoes += 1;
        let arr: [u8; 6] = combo.try_into().expect("6 numbers");
        let game = MegaSena::from_sorted(0, String::new(), arr).expect("validated pool");
        if pipeline.as_ref().is_none_or(|p| p.run(&game)) {
            jogos.push(GeneratedGame::from(&game));
        }
    });

    Ok(DesdobramentoOutput {
        total_combinacoes,
        total_aprovadas: jogos.len(),
        jogos,
    })
}

pub fn desdobrar_lotofacil(
    historico: &[Lotofacil],
    numeros: &[u8],
    filtrar: bool,
    configs: Option<&[HeuristicConfig]>,
) -> Result<DesdobramentoOutput, String> {
    let pool = validate_pool(numeros, LF_DESDOBRAMENTO_MIN, LF_DESDOBRAMENTO_MAX, 25)?;
    let pipeline = if filtrar {
        Some(build_lotofacil_pipeline(historico, configs))
    } else {
        None
    };

    let mut total_combinacoes = 0usize;
    let mut jogos = Vec::new();

    for_each_combination(&pool, 15, |combo| {
        total_combinacoes += 1;
        let arr: [u8; 15] = combo.try_into().expect("15 numbers");
        let game = Lotofacil::from_sorted(0, String::new(), arr).expect("validated pool");
        if pipeline.as_ref().is_none_or(|p| p.run(&game)) {
            jogos.push(GeneratedGame::from(&game));
        }
    });

    Ok(DesdobramentoOutput {
        total_combinacoes,
        total_aprovadas: jogos.len(),
        jogos,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desdobrar_mega_sena_exact_counts_and_uniqueness() {
        let out7 = desdobrar_mega_sena(&[], &[5, 12, 23, 34, 45, 56, 60], false, None).unwrap();
        assert_eq!(out7.total_combinacoes, 7);
        assert_eq!(out7.total_aprovadas, 7);
        assert_eq!(out7.jogos.len(), 7);

        let out8 = desdobrar_mega_sena(&[], &[1, 8, 15, 22, 29, 36, 43, 50], false, None).unwrap();
        assert_eq!(out8.total_combinacoes, 28);
        let unique: std::collections::HashSet<Vec<u8>> =
            out8.jogos.iter().map(|g| g.numeros.clone()).collect();
        assert_eq!(unique.len(), 28);
    }

    #[test]
    fn desdobrar_mega_sena_validates_bounds_and_duplicates() {
        assert!(desdobrar_mega_sena(&[], &[1, 2, 3, 4, 5, 6], false, None).is_err());
        let too_many: Vec<u8> = (1..=16).collect();
        assert!(desdobrar_mega_sena(&[], &too_many, false, None).is_err());
        assert!(desdobrar_mega_sena(&[], &[1, 1, 10, 20, 30, 40, 50], false, None).is_err());
        assert!(desdobrar_mega_sena(&[], &[0, 10, 20, 30, 40, 50, 61], false, None).is_err());
    }

    #[test]
    fn desdobrar_mega_sena_with_heuristic_filter() {
        let out = desdobrar_mega_sena(&[], &[1, 2, 3, 4, 5, 6, 50], true, None).unwrap();
        assert_eq!(out.total_combinacoes, 7);
        assert!(out.total_aprovadas < 7);
        assert_eq!(out.jogos.len(), out.total_aprovadas);
    }

    #[test]
    fn desdobrar_lotofacil_exact_count_and_bounds() {
        let nums16: Vec<u8> = (1..=16).collect();
        let out = desdobrar_lotofacil(&[], &nums16, false, None).unwrap();
        assert_eq!(out.total_combinacoes, 16);
        assert_eq!(out.jogos.len(), 16);

        let too_few: Vec<u8> = (1..=15).collect();
        assert!(desdobrar_lotofacil(&[], &too_few, false, None).is_err());
        let too_many: Vec<u8> = (1..=21).collect();
        assert!(desdobrar_lotofacil(&[], &too_many, false, None).is_err());
    }
}
