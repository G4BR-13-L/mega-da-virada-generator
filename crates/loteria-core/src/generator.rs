use std::collections::HashSet;

use rand::seq::IteratorRandom;
use serde::{Deserialize, Serialize};

use crate::heuristics::{HeuristicConfig, build_lotofacil_pipeline, build_mega_sena_pipeline};
use crate::model::{Lotofacil, MegaSena};

pub const MAX_ATTEMPTS_PER_GAME: usize = 100_000;
pub const MAX_GAMES_PER_REQUEST: usize = 500;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GeneratedGame {
    pub numeros: Vec<u8>,
    pub soma: u16,
    pub pares: u8,
    pub impares: u8,
}

impl From<&MegaSena> for GeneratedGame {
    fn from(m: &MegaSena) -> Self {
        let pares = m.pares();
        Self {
            numeros: m.bolas.to_vec(),
            soma: m.soma(),
            pares,
            impares: 6 - pares,
        }
    }
}

impl From<&Lotofacil> for GeneratedGame {
    fn from(l: &Lotofacil) -> Self {
        let pares = l.pares();
        Self {
            numeros: l.bolas.to_vec(),
            soma: l.soma(),
            pares,
            impares: 15 - pares,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerationOutput {
    pub jogos: Vec<GeneratedGame>,
    pub tentativas_totais: usize,
    pub aviso: Option<String>,
}

pub fn generate_mega_sena(
    historico: &[MegaSena],
    quantidade: usize,
    configs: Option<&[HeuristicConfig]>,
) -> Result<GenerationOutput, String> {
    if quantidade == 0 || quantidade > MAX_GAMES_PER_REQUEST {
        return Err(format!(
            "Quantidade deve estar entre 1 e {MAX_GAMES_PER_REQUEST}."
        ));
    }

    let pipeline = build_mega_sena_pipeline(historico, configs);
    let max_attempts = quantidade.saturating_mul(MAX_ATTEMPTS_PER_GAME);
    let mut rng = rand::rng();
    let mut seen_masks = HashSet::with_capacity(quantidade);
    let mut jogos = Vec::with_capacity(quantidade);
    let mut tentativas_totais = 0usize;
    let mut consecutive_misses = 0usize;

    while jogos.len() < quantidade
        && tentativas_totais < max_attempts
        && consecutive_misses < MAX_ATTEMPTS_PER_GAME
    {
        tentativas_totais += 1;
        let sample = (1u8..=60u8).choose_multiple(&mut rng, 6);
        let arr: [u8; 6] = sample.try_into().expect("6 numbers sampled");
        let candidate = MegaSena::from_sorted(0, String::new(), arr)?;

        if seen_masks.contains(&candidate.bitmask) {
            consecutive_misses += 1;
            continue;
        }
        if pipeline.run(&candidate) {
            seen_masks.insert(candidate.bitmask);
            jogos.push(GeneratedGame::from(&candidate));
            consecutive_misses = 0;
        } else {
            consecutive_misses += 1;
        }
    }

    let aviso = if jogos.len() < quantidade {
        Some(format!(
            "Limite de tentativas sem sucesso atingido ({} de {quantidade} jogos gerados após {tentativas_totais} tentativas). Tente relaxar alguma heurística ou aumentar a tolerância de colisão.",
            jogos.len()
        ))
    } else {
        None
    };

    Ok(GenerationOutput {
        jogos,
        tentativas_totais,
        aviso,
    })
}

pub fn generate_lotofacil(
    historico: &[Lotofacil],
    quantidade: usize,
    configs: Option<&[HeuristicConfig]>,
) -> Result<GenerationOutput, String> {
    if quantidade == 0 || quantidade > MAX_GAMES_PER_REQUEST {
        return Err(format!(
            "Quantidade deve estar entre 1 e {MAX_GAMES_PER_REQUEST}."
        ));
    }

    let pipeline = build_lotofacil_pipeline(historico, configs);
    let max_attempts = quantidade.saturating_mul(MAX_ATTEMPTS_PER_GAME);
    let mut rng = rand::rng();
    let mut seen_masks = HashSet::with_capacity(quantidade);
    let mut jogos = Vec::with_capacity(quantidade);
    let mut tentativas_totais = 0usize;
    let mut consecutive_misses = 0usize;

    while jogos.len() < quantidade
        && tentativas_totais < max_attempts
        && consecutive_misses < MAX_ATTEMPTS_PER_GAME
    {
        tentativas_totais += 1;
        let sample = (1u8..=25u8).choose_multiple(&mut rng, 15);
        let arr: [u8; 15] = sample.try_into().expect("15 numbers sampled");
        let candidate = Lotofacil::from_sorted(0, String::new(), arr)?;

        if seen_masks.contains(&candidate.bitmask) {
            consecutive_misses += 1;
            continue;
        }
        if pipeline.run(&candidate) {
            seen_masks.insert(candidate.bitmask);
            jogos.push(GeneratedGame::from(&candidate));
            consecutive_misses = 0;
        } else {
            consecutive_misses += 1;
        }
    }

    let aviso = if jogos.len() < quantidade {
        Some(format!(
            "Limite de tentativas sem sucesso atingido ({} de {quantidade} jogos gerados após {tentativas_totais} tentativas). Tente relaxar alguma heurística ou aumentar a tolerância de colisão.",
            jogos.len()
        ))
    } else {
        None
    };

    Ok(GenerationOutput {
        jogos,
        tentativas_totais,
        aviso,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_requested_unique_mega_sena_games() {
        let hist = vec![MegaSena::from_slice(&[5, 12, 23, 34, 45, 56]).unwrap()];
        let out = generate_mega_sena(&hist, 5, None).unwrap();
        assert_eq!(out.jogos.len(), 5);
        assert!(out.aviso.is_none());
        let unique: HashSet<Vec<u8>> = out.jogos.iter().map(|g| g.numeros.clone()).collect();
        assert_eq!(unique.len(), 5);
    }

    #[test]
    fn rejects_invalid_quantities() {
        assert!(generate_mega_sena(&[], 0, None).is_err());
        assert!(generate_mega_sena(&[], 501, None).is_err());
        assert!(generate_lotofacil(&[], 0, None).is_err());
        assert!(generate_lotofacil(&[], 501, None).is_err());
    }

    #[test]
    fn stops_at_attempt_cap_with_warning_when_heuristics_impossible() {
        let hist: Vec<MegaSena> = (0..10)
            .map(|i| {
                let base = (i * 6 + 1) as u8;
                MegaSena::from_slice(&[base, base + 1, base + 2, base + 3, base + 4, base + 5])
                    .unwrap()
            })
            .collect();
        let cfg = vec![HeuristicConfig {
            id: "colisao_historico".into(),
            enabled: true,
            tolerancia: Some(1),
        }];
        let out = generate_mega_sena(&hist, 1, Some(&cfg)).unwrap();
        assert_eq!(out.jogos.len(), 0);
        assert_eq!(out.tentativas_totais, MAX_ATTEMPTS_PER_GAME);
        assert!(out.aviso.is_some());
    }

    #[test]
    fn stops_at_consecutive_miss_cap_even_for_large_quantidade() {
        let hist: Vec<MegaSena> = (0..10)
            .map(|i| {
                let base = (i * 6 + 1) as u8;
                MegaSena::from_slice(&[base, base + 1, base + 2, base + 3, base + 4, base + 5])
                    .unwrap()
            })
            .collect();
        let cfg = vec![HeuristicConfig {
            id: "colisao_historico".into(),
            enabled: true,
            tolerancia: Some(1),
        }];
        let out = generate_mega_sena(&hist, 50, Some(&cfg)).unwrap();
        assert_eq!(out.jogos.len(), 0);
        assert_eq!(out.tentativas_totais, MAX_ATTEMPTS_PER_GAME);
        assert!(out.aviso.is_some());
    }

    #[test]
    fn generates_requested_unique_lotofacil_games() {
        let hist = vec![
            Lotofacil::from_slice(&[1, 2, 3, 5, 7, 9, 10, 12, 14, 16, 18, 19, 21, 23, 25]).unwrap(),
        ];
        let out = generate_lotofacil(&hist, 3, None).unwrap();
        assert_eq!(out.jogos.len(), 3);
        assert!(out.aviso.is_none());
    }
}
