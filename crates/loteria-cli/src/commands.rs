//! Módulo de comandos — mantido para documentação da API.
//! Os handlers reais estão em `src/api.rs` (axum HTTP).
//!
//! DTOs públicos usados por ambos.

use serde::{Deserialize, Serialize};
use crate::domain::heuristics::HeuristicConfig;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JogoDto {
    pub numeros: Vec<i64>,
    pub soma: u16,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GeneracaoConfig {
    pub quantidade: u8,
    pub heuristicas: Vec<HeuristicConfig>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct EstatisticasDto {
    pub total_historico: usize,
    pub soma_min: u16,
    pub soma_max: u16,
    pub soma_media: f64,
}
