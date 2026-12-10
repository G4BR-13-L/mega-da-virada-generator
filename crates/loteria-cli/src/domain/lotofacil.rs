use core::fmt;
use std::collections::HashSet;

use serde::{Deserialize, Serialize};

/// Representa um sorteio (histórico ou gerado) da Lotofácil.
/// 15 bolas de 1 a 25.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Lotofacil {
    pub id: i64,
    pub concurso: i64,
    pub data: String,
    pub bola_1: Option<i64>,
    pub bola_2: Option<i64>,
    pub bola_3: Option<i64>,
    pub bola_4: Option<i64>,
    pub bola_5: Option<i64>,
    pub bola_6: Option<i64>,
    pub bola_7: Option<i64>,
    pub bola_8: Option<i64>,
    pub bola_9: Option<i64>,
    pub bola_10: Option<i64>,
    pub bola_11: Option<i64>,
    pub bola_12: Option<i64>,
    pub bola_13: Option<i64>,
    pub bola_14: Option<i64>,
    pub bola_15: Option<i64>,
    pub inserted_at: String,
    /// Conjunto de números (sem ordem) — componente ECS do jogo
    pub set: HashSet<i64>,
    pub generated_by_rust: bool,
}

impl Lotofacil {
    pub fn soma(&self) -> u16 {
        self.set.iter().map(|&n| n as u16).sum()
    }

    /// Retorna a máscara de bits (25 números cabem num u32)
    pub fn bitmask(&self) -> u32 {
        let mut mask = 0u32;
        for &n in &self.set {
            if n >= 1 && n <= 25 {
                mask |= 1u32 << (n - 1);
            }
        }
        mask
    }

    /// Interseção ultrarrápida usando contagem de bits (POPCNT)
    pub fn intersecao(&self, other: &Lotofacil) -> u8 {
        (self.bitmask() & other.bitmask()).count_ones() as u8
    }

    /// Constrói o HashSet a partir das bolas individuais (necessário após deserialização)
    pub fn build_set(&mut self) {
        self.set.clear();
        for b in [
            self.bola_1, self.bola_2, self.bola_3, self.bola_4, self.bola_5,
            self.bola_6, self.bola_7, self.bola_8, self.bola_9, self.bola_10,
            self.bola_11, self.bola_12, self.bola_13, self.bola_14, self.bola_15,
        ] {
            if let Some(v) = b {
                self.set.insert(v);
            }
        }
    }

    /// Retorna os números ordenados
    pub fn numeros_ordenados(&self) -> Vec<i64> {
        let mut v: Vec<i64> = self.set.iter().cloned().collect();
        v.sort_unstable();
        v
    }
}

impl fmt::Display for Lotofacil {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let nums = self.numeros_ordenados();
        write!(f, "{:?}", nums)
    }
}
