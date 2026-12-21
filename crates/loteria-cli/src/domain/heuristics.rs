//! # Módulo de Heurísticas — Padrão ECS
//!
//! Arquitetura Entity-Component-System adaptada para validação de jogos:
//!
//! - **Entity**   = Jogo candidato (MegaSena ou Lotofacil)
//! - **Component**= Dados do jogo (HashSet de números, soma, etc.)
//! - **System**   = Heurística (implementa `Heuristic<T>`)
//! - **World**    = `HeuristicPipeline<T>` — executa os systems em sequência

use rayon::prelude::*;
use serde::{Deserialize, Serialize};

use crate::domain::{lotofacil::Lotofacil, mega_sena::MegaSena};

// ─────────────────────────────────────────────────────────────────────────────
// ECS Core Trait  (System)
// ─────────────────────────────────────────────────────────────────────────────

/// Trait que todo System (heurística) deve implementar.
/// Retorna `true` se o jogo PASSA na heurística (é válido).
pub trait Heuristic<T>: Send + Sync {
    fn id(&self) -> &'static str;
    fn name(&self) -> &'static str;
    fn description(&self) -> &'static str;
    fn apply(&self, jogo: &T, historico: &[T]) -> bool;
}

// ─────────────────────────────────────────────────────────────────────────────
// Info para serialização / UI
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeuristicInfo {
    pub id: String,
    pub name: String,
    pub description: String,
    pub enabled: bool,
}

/// Configuração de heurística recebida da UI / API / CLI
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeuristicConfig {
    pub id: String,
    pub enabled: bool,
    /// Parâmetro de tolerância — usado por heurísticas que precisam (ex: colisão)
    pub tolerancia: Option<u8>,
}

// ─────────────────────────────────────────────────────────────────────────────
// Pipeline  (World)
// ─────────────────────────────────────────────────────────────────────────────

pub struct HeuristicPipeline<T> {
    pub heuristics: Vec<(bool, Box<dyn Heuristic<T>>)>,
}

impl<T: Send + Sync> HeuristicPipeline<T> {
    pub fn new(heuristics: Vec<(bool, Box<dyn Heuristic<T>>)>) -> Self {
        Self { heuristics }
    }

    /// Executa todos os systems habilitados. Retorna true se o jogo passa em todos.
    pub fn run(&self, jogo: &T, historico: &[T]) -> bool {
        self.heuristics
            .iter()
            .filter(|(enabled, _)| *enabled)
            .all(|(_, h)| h.apply(jogo, historico))
    }

    /// Retorna metadados de cada heurística (para a UI)
    pub fn infos(&self) -> Vec<HeuristicInfo> {
        self.heuristics
            .iter()
            .map(|(enabled, h)| HeuristicInfo {
                id: h.id().to_string(),
                name: h.name().to_string(),
                description: h.description().to_string(),
                enabled: *enabled,
            })
            .collect()
    }
}

// ═════════════════════════════════════════════════════════════════════════════
//  MEGA-SENA — Systems (Heurísticas)
// ═════════════════════════════════════════════════════════════════════════════

/// Range de soma calculado a partir do histórico real
pub struct SomaRangeMegaSena {
    pub min: u16,
    pub max: u16,
}

impl SomaRangeMegaSena {
    pub fn from_historico(historico: &[MegaSena]) -> Self {
        let mut min: u16 = 346;
        let mut max: u16 = 0;
        for j in historico.iter().filter(|j| !j.generated_by_rust) {
            let s = j.soma();
            if s < min { min = s; }
            if s > max { max = s; }
        }
        if min >= max {
            min = 100;
            max = 290;
        }
        Self { min, max }
    }
}

impl Heuristic<MegaSena> for SomaRangeMegaSena {
    fn id(&self) -> &'static str { "soma_range" }
    fn name(&self) -> &'static str { "Range de Soma" }
    fn description(&self) -> &'static str {
        "A soma dos 6 números deve estar dentro do intervalo histórico observado"
    }
    fn apply(&self, jogo: &MegaSena, _: &[MegaSena]) -> bool {
        let s = jogo.soma();
        s >= self.min && s <= self.max
    }
}

// ─────────────────────────────────────────────────────────────────────────────

pub struct ParidadeMegaSena;

impl Heuristic<MegaSena> for ParidadeMegaSena {
    fn id(&self) -> &'static str { "paridade" }
    fn name(&self) -> &'static str { "Paridade Balanceada" }
    fn description(&self) -> &'static str { "Entre 2 e 4 números pares nos 6 sorteados" }
    fn apply(&self, jogo: &MegaSena, _: &[MegaSena]) -> bool {
        let pares = jogo.set.iter().filter(|n| **n % 2 == 0).count();
        pares >= 2 && pares <= 4
    }
}

// ─────────────────────────────────────────────────────────────────────────────

pub struct DistribuicaoDezenasMS;

impl Heuristic<MegaSena> for DistribuicaoDezenasMS {
    fn id(&self) -> &'static str { "distribuicao_dezenas" }
    fn name(&self) -> &'static str { "Distribuição por Dezenas" }
    fn description(&self) -> &'static str {
        "Números distribuídos em pelo menos 4 das 6 faixas de 10 (1-10, 11-20, …)"
    }
    fn apply(&self, jogo: &MegaSena, _: &[MegaSena]) -> bool {
        let mut buckets = [false; 6];
        for n in &jogo.set {
            let idx = ((*n as usize) - 1) / 10;
            if idx < 6 { buckets[idx] = true; }
        }
        buckets.iter().filter(|b| **b).count() >= 4
    }
}

// ─────────────────────────────────────────────────────────────────────────────

pub struct ConsecutivosMegaSena;

impl Heuristic<MegaSena> for ConsecutivosMegaSena {
    fn id(&self) -> &'static str { "consecutivos" }
    fn name(&self) -> &'static str { "Limite de Consecutivos" }
    fn description(&self) -> &'static str { "Máximo de 2 números consecutivos na sequência" }
    fn apply(&self, jogo: &MegaSena, _: &[MegaSena]) -> bool {
        let mut v = [0i64; 6];
        for (idx, &n) in jogo.set.iter().enumerate().take(6) {
            v[idx] = n;
        }
        v.sort_unstable();

        let mut seq = 1usize;
        for i in 1..6 {
            if v[i] == v[i - 1] + 1 {
                seq += 1;
                if seq >= 3 { return false; }
            } else {
                seq = 1;
            }
        }
        true
    }
}

// ─────────────────────────────────────────────────────────────────────────────

pub struct RangeMinimoMegaSena;

impl Heuristic<MegaSena> for RangeMinimoMegaSena {
    fn id(&self) -> &'static str { "range_minimo" }
    fn name(&self) -> &'static str { "Range Mínimo" }
    fn description(&self) -> &'static str {
        "Diferença entre maior e menor número deve ser superior a 25"
    }
    fn apply(&self, jogo: &MegaSena, _: &[MegaSena]) -> bool {
        let min = jogo.set.iter().min().unwrap_or(&0);
        let max = jogo.set.iter().max().unwrap_or(&0);
        max - min > 25
    }
}

// ─────────────────────────────────────────────────────────────────────────────

pub struct BalanceamentoBaixoAltoMS;

impl Heuristic<MegaSena> for BalanceamentoBaixoAltoMS {
    fn id(&self) -> &'static str { "balanceamento_baixo_alto" }
    fn name(&self) -> &'static str { "Balanceamento Baixo/Alto" }
    fn description(&self) -> &'static str { "Entre 2 e 4 números do grupo baixo (≤ 30)" }
    fn apply(&self, jogo: &MegaSena, _: &[MegaSena]) -> bool {
        let baixos = jogo.set.iter().filter(|n| **n <= 30).count();
        baixos >= 2 && baixos <= 4
    }
}

// ─────────────────────────────────────────────────────────────────────────────

/// Anti-colisão ultrarrápida usando máscaras de bits pré-calculadas
pub struct ColisaoHistoricoMegaSena {
    pub tolerancia: u8,
    pub historico_masks: Vec<u64>,
}

impl ColisaoHistoricoMegaSena {
    pub fn new(tolerancia: u8, historico: &[MegaSena]) -> Self {
        let historico_masks = historico.iter().map(|h| h.bitmask()).collect();
        Self { tolerancia, historico_masks }
    }
}

impl Heuristic<MegaSena> for ColisaoHistoricoMegaSena {
    fn id(&self) -> &'static str { "colisao_historico" }
    fn name(&self) -> &'static str { "Anti-Colisão com Histórico" }
    fn description(&self) -> &'static str {
        "Rejeita sequências com N ou mais números que já caíram juntos na história"
    }
    fn apply(&self, jogo: &MegaSena, _: &[MegaSena]) -> bool {
        let mask = jogo.bitmask();
        let tol = self.tolerancia as u32;
        !self.historico_masks
            .par_iter()
            .any(|&h_mask| (mask & h_mask).count_ones() >= tol)
    }
}

// ═════════════════════════════════════════════════════════════════════════════
//  LOTOFÁCIL — Systems (Heurísticas)
// ═════════════════════════════════════════════════════════════════════════════

pub struct SomaRangeLotofacil {
    pub min: u16,
    pub max: u16,
}

impl SomaRangeLotofacil {
    pub fn from_historico(historico: &[Lotofacil]) -> Self {
        let mut min: u16 = 270;
        let mut max: u16 = 120;
        for j in historico.iter().filter(|j| !j.generated_by_rust) {
            let s = j.soma();
            if s < min { min = s; }
            if s > max { max = s; }
        }
        if min >= max { min = 150; max = 230; }
        Self { min, max }
    }
}

impl Heuristic<Lotofacil> for SomaRangeLotofacil {
    fn id(&self) -> &'static str { "lf_soma_range" }
    fn name(&self) -> &'static str { "Range de Soma" }
    fn description(&self) -> &'static str {
        "A soma dos 15 números deve estar dentro do intervalo histórico"
    }
    fn apply(&self, jogo: &Lotofacil, _: &[Lotofacil]) -> bool {
        let s = jogo.soma();
        s >= self.min && s <= self.max
    }
}

// ─────────────────────────────────────────────────────────────────────────────

pub struct ParidadeLotofacil;

impl Heuristic<Lotofacil> for ParidadeLotofacil {
    fn id(&self) -> &'static str { "lf_paridade" }
    fn name(&self) -> &'static str { "Paridade Balanceada" }
    fn description(&self) -> &'static str {
        "Entre 6 e 9 números pares nos 15 sorteados (1-25)"
    }
    fn apply(&self, jogo: &Lotofacil, _: &[Lotofacil]) -> bool {
        let pares = jogo.set.iter().filter(|n| **n % 2 == 0).count();
        pares >= 6 && pares <= 9
    }
}

// ─────────────────────────────────────────────────────────────────────────────

pub struct ConsecutivosLotofacil {
    pub max_seq: usize,
}

impl Heuristic<Lotofacil> for ConsecutivosLotofacil {
    fn id(&self) -> &'static str { "lf_consecutivos" }
    fn name(&self) -> &'static str { "Limite de Consecutivos" }
    fn description(&self) -> &'static str {
        "Máximo de 4 números consecutivos na sequência de 15"
    }
    fn apply(&self, jogo: &Lotofacil, _: &[Lotofacil]) -> bool {
        let mut v = [0i64; 15];
        for (idx, &n) in jogo.set.iter().enumerate().take(15) {
            v[idx] = n;
        }
        v.sort_unstable();

        let mut seq = 1usize;
        for i in 1..15 {
            if v[i] == v[i - 1] + 1 {
                seq += 1;
                if seq > self.max_seq { return false; }
            } else {
                seq = 1;
            }
        }
        true
    }
}

// ─────────────────────────────────────────────────────────────────────────────

pub struct ColisaoHistoricoLotofacil {
    pub tolerancia: u8,
    pub historico_masks: Vec<u32>,
}

impl ColisaoHistoricoLotofacil {
    pub fn new(tolerancia: u8, historico: &[Lotofacil]) -> Self {
        let historico_masks = historico.iter().map(|h| h.bitmask()).collect();
        Self { tolerancia, historico_masks }
    }
}

impl Heuristic<Lotofacil> for ColisaoHistoricoLotofacil {
    fn id(&self) -> &'static str { "lf_colisao_historico" }
    fn name(&self) -> &'static str { "Anti-Colisão com Histórico" }
    fn description(&self) -> &'static str {
        "Rejeita sequências com N ou mais números que já caíram juntos na história"
    }
    fn apply(&self, jogo: &Lotofacil, _: &[Lotofacil]) -> bool {
        let mask = jogo.bitmask();
        let tol = self.tolerancia as u32;
        !self.historico_masks
            .par_iter()
            .any(|&h_mask| (mask & h_mask).count_ones() >= tol)
    }
}

// ═════════════════════════════════════════════════════════════════════════════
//  Factory functions — constroem pipelines com/sem configurações da UI
// ═════════════════════════════════════════════════════════════════════════════

fn is_enabled(configs: Option<&[HeuristicConfig]>, id: &str, default: bool) -> bool {
    configs
        .and_then(|c| c.iter().find(|h| h.id == id))
        .map(|h| h.enabled)
        .unwrap_or(default)
}

fn tolerancia_from(configs: Option<&[HeuristicConfig]>, id: &str, default: u8) -> u8 {
    configs
        .and_then(|c| c.iter().find(|h| h.id == id))
        .and_then(|h| h.tolerancia)
        .unwrap_or(default)
}

/// Constrói o pipeline padrão da Mega-Sena.
/// `configs` — lista de configurações vindas da UI / API / CLI (opcional).
pub fn build_mega_sena_pipeline(
    historico: &[MegaSena],
    configs: Option<&[HeuristicConfig]>,
) -> HeuristicPipeline<MegaSena> {
    // Padrão: 5 (rejeita se repetir 5 ou 6 acertos em relação a qualquer sorteio histórico)
    let tol = tolerancia_from(configs, "colisao_historico", 5);

    let heuristics: Vec<(bool, Box<dyn Heuristic<MegaSena>>)> = vec![
        (is_enabled(configs, "soma_range",             true),  Box::new(SomaRangeMegaSena::from_historico(historico))),
        (is_enabled(configs, "paridade",               true),  Box::new(ParidadeMegaSena)),
        (is_enabled(configs, "distribuicao_dezenas",   true),  Box::new(DistribuicaoDezenasMS)),
        (is_enabled(configs, "consecutivos",           true),  Box::new(ConsecutivosMegaSena)),
        (is_enabled(configs, "range_minimo",           true),  Box::new(RangeMinimoMegaSena)),
        (is_enabled(configs, "balanceamento_baixo_alto",true), Box::new(BalanceamentoBaixoAltoMS)),
        (is_enabled(configs, "colisao_historico",      true),  Box::new(ColisaoHistoricoMegaSena::new(tol, historico))),
    ];
    HeuristicPipeline::new(heuristics)
}

/// Constrói o pipeline padrão da Lotofácil.
pub fn build_lotofacil_pipeline(
    historico: &[Lotofacil],
    configs: Option<&[HeuristicConfig]>,
) -> HeuristicPipeline<Lotofacil> {
    // Padrão: 14 (rejeita se repetir 14 ou 15 acertos em relação a qualquer sorteio histórico)
    let tol = tolerancia_from(configs, "lf_colisao_historico", 14);

    let heuristics: Vec<(bool, Box<dyn Heuristic<Lotofacil>>)> = vec![
        (is_enabled(configs, "lf_soma_range",       true), Box::new(SomaRangeLotofacil::from_historico(historico))),
        (is_enabled(configs, "lf_paridade",         true), Box::new(ParidadeLotofacil)),
        (is_enabled(configs, "lf_consecutivos",     true), Box::new(ConsecutivosLotofacil { max_seq: 4 })),
        (is_enabled(configs, "lf_colisao_historico",true), Box::new(ColisaoHistoricoLotofacil::new(tol, historico))),
    ];
    HeuristicPipeline::new(heuristics)
}

/// Metadados das heurísticas da Mega-Sena (para a UI)
pub fn mega_sena_heuristic_infos() -> Vec<HeuristicInfo> {
    vec![
        HeuristicInfo { id: "soma_range".into(),             name: "Range de Soma".into(),             description: "A soma dos 6 números deve estar dentro do intervalo histórico".into(),              enabled: true },
        HeuristicInfo { id: "paridade".into(),               name: "Paridade Balanceada".into(),        description: "Entre 2 e 4 números pares nos 6 sorteados".into(),                                  enabled: true },
        HeuristicInfo { id: "distribuicao_dezenas".into(),   name: "Distribuição por Dezenas".into(),   description: "Números distribuídos em pelo menos 4 das 6 faixas de 10".into(),                     enabled: true },
        HeuristicInfo { id: "consecutivos".into(),           name: "Limite de Consecutivos".into(),     description: "Máximo de 2 números consecutivos".into(),                                            enabled: true },
        HeuristicInfo { id: "range_minimo".into(),           name: "Range Mínimo".into(),               description: "Diferença entre maior e menor > 25".into(),                                          enabled: true },
        HeuristicInfo { id: "balanceamento_baixo_alto".into(),name: "Balanceamento Baixo/Alto".into(),  description: "Entre 2 e 4 números ≤ 30".into(),                                                    enabled: true },
        HeuristicInfo { id: "colisao_historico".into(),      name: "Anti-Colisão com Histórico".into(), description: "Rejeita se N+ números já caíram juntos no histórico (tolerância=5)".into(),         enabled: true },
    ]
}

/// Metadados das heurísticas da Lotofácil (para a UI)
pub fn lotofacil_heuristic_infos() -> Vec<HeuristicInfo> {
    vec![
        HeuristicInfo { id: "lf_soma_range".into(),        name: "Range de Soma".into(),             description: "A soma dos 15 números deve estar dentro do intervalo histórico".into(),             enabled: true },
        HeuristicInfo { id: "lf_paridade".into(),          name: "Paridade Balanceada".into(),        description: "Entre 6 e 9 números pares nos 15 sorteados".into(),                                 enabled: true },
        HeuristicInfo { id: "lf_consecutivos".into(),      name: "Limite de Consecutivos".into(),     description: "Máximo de 4 números consecutivos na sequência".into(),                              enabled: true },
        HeuristicInfo { id: "lf_colisao_historico".into(), name: "Anti-Colisão com Histórico".into(), description: "Rejeita se 14+ números já caíram juntos no histórico (tolerância=14)".into(),      enabled: true },
    ]
}
