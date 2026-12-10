#[cfg(not(target_arch = "wasm32"))]
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

use crate::model::{Lotofacil, MegaSena};

pub trait Heuristic<T>: Send + Sync {
    fn id(&self) -> &'static str;
    fn name(&self) -> &'static str;
    fn description(&self) -> &'static str;
    fn apply(&self, jogo: &T) -> bool;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeuristicInfo {
    pub id: String,
    pub name: String,
    pub description: String,
    pub enabled: bool,
    pub tolerancia_padrao: Option<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeuristicConfig {
    pub id: String,
    pub enabled: bool,
    pub tolerancia: Option<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeuristicCheck {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    pub passed: bool,
}

pub struct HeuristicPipeline<T> {
    pub heuristics: Vec<(bool, Box<dyn Heuristic<T>>)>,
}

impl<T: Send + Sync> HeuristicPipeline<T> {
    pub fn new(heuristics: Vec<(bool, Box<dyn Heuristic<T>>)>) -> Self {
        Self { heuristics }
    }

    pub fn run(&self, jogo: &T) -> bool {
        self.heuristics
            .iter()
            .filter(|(enabled, _)| *enabled)
            .all(|(_, h)| h.apply(jogo))
    }

    pub fn evaluate(&self, jogo: &T) -> Vec<HeuristicCheck> {
        self.heuristics
            .iter()
            .map(|(enabled, h)| HeuristicCheck {
                id: h.id().to_string(),
                name: h.name().to_string(),
                enabled: *enabled,
                passed: h.apply(jogo),
            })
            .collect()
    }
}

// ─── Mega-Sena Heuristics ────────────────────────────────────────────────────

pub struct SomaRangeMegaSena {
    pub min: u16,
    pub max: u16,
}

impl SomaRangeMegaSena {
    pub fn from_historico(historico: &[MegaSena]) -> Self {
        let mut min: u16 = 346;
        let mut max: u16 = 0;
        for j in historico {
            let s = j.soma();
            if s < min {
                min = s;
            }
            if s > max {
                max = s;
            }
        }
        if min >= max {
            min = 100;
            max = 290;
        }
        Self { min, max }
    }
}

impl Heuristic<MegaSena> for SomaRangeMegaSena {
    fn id(&self) -> &'static str {
        "soma_range"
    }
    fn name(&self) -> &'static str {
        "Range de Soma"
    }
    fn description(&self) -> &'static str {
        "A soma dos 6 números deve estar dentro do intervalo histórico observado"
    }
    fn apply(&self, jogo: &MegaSena) -> bool {
        let s = jogo.soma();
        s >= self.min && s <= self.max
    }
}

pub struct ParidadeMegaSena;

impl Heuristic<MegaSena> for ParidadeMegaSena {
    fn id(&self) -> &'static str {
        "paridade"
    }
    fn name(&self) -> &'static str {
        "Paridade Balanceada"
    }
    fn description(&self) -> &'static str {
        "Entre 2 e 4 números pares nos 6 sorteados"
    }
    fn apply(&self, jogo: &MegaSena) -> bool {
        let pares = jogo.pares();
        (2..=4).contains(&pares)
    }
}

pub struct DistribuicaoDezenasMS;

impl Heuristic<MegaSena> for DistribuicaoDezenasMS {
    fn id(&self) -> &'static str {
        "distribuicao_dezenas"
    }
    fn name(&self) -> &'static str {
        "Distribuição por Dezenas"
    }
    fn description(&self) -> &'static str {
        "Números distribuídos em pelo menos 4 das 6 faixas de 10 (1-10, 11-20, …)"
    }
    fn apply(&self, jogo: &MegaSena) -> bool {
        let mut buckets = [false; 6];
        for &n in &jogo.bolas {
            let idx = ((n as usize) - 1) / 10;
            if idx < 6 {
                buckets[idx] = true;
            }
        }
        buckets.iter().filter(|&&b| b).count() >= 4
    }
}

pub struct ConsecutivosMegaSena;

impl Heuristic<MegaSena> for ConsecutivosMegaSena {
    fn id(&self) -> &'static str {
        "consecutivos"
    }
    fn name(&self) -> &'static str {
        "Limite de Consecutivos"
    }
    fn description(&self) -> &'static str {
        "Máximo de 2 números consecutivos na sequência"
    }
    fn apply(&self, jogo: &MegaSena) -> bool {
        let v = &jogo.bolas;
        let mut seq = 1usize;
        for i in 1..6 {
            if v[i] == v[i - 1] + 1 {
                seq += 1;
                if seq >= 3 {
                    return false;
                }
            } else {
                seq = 1;
            }
        }
        true
    }
}

pub struct RangeMinimoMegaSena;

impl Heuristic<MegaSena> for RangeMinimoMegaSena {
    fn id(&self) -> &'static str {
        "range_minimo"
    }
    fn name(&self) -> &'static str {
        "Range Mínimo"
    }
    fn description(&self) -> &'static str {
        "Diferença entre maior e menor número deve ser superior a 25"
    }
    fn apply(&self, jogo: &MegaSena) -> bool {
        jogo.bolas[5].saturating_sub(jogo.bolas[0]) > 25
    }
}

pub struct BalanceamentoBaixoAltoMS;

impl Heuristic<MegaSena> for BalanceamentoBaixoAltoMS {
    fn id(&self) -> &'static str {
        "balanceamento_baixo_alto"
    }
    fn name(&self) -> &'static str {
        "Balanceamento Baixo/Alto"
    }
    fn description(&self) -> &'static str {
        "Entre 2 e 4 números do grupo baixo (≤ 30)"
    }
    fn apply(&self, jogo: &MegaSena) -> bool {
        let baixos = jogo.bolas.iter().filter(|&&n| n <= 30).count();
        (2..=4).contains(&baixos)
    }
}

pub struct ColisaoHistoricoMegaSena {
    pub tolerancia: u8,
    pub historico_masks: Vec<u64>,
}

impl ColisaoHistoricoMegaSena {
    pub fn new(tolerancia: u8, historico: &[MegaSena]) -> Self {
        let historico_masks = historico.iter().map(|h| h.bitmask()).collect();
        Self {
            tolerancia,
            historico_masks,
        }
    }
}

impl Heuristic<MegaSena> for ColisaoHistoricoMegaSena {
    fn id(&self) -> &'static str {
        "colisao_historico"
    }
    fn name(&self) -> &'static str {
        "Anti-Colisão com Histórico"
    }
    fn description(&self) -> &'static str {
        "Rejeita sequências com N ou mais números que já caíram juntos na história"
    }
    fn apply(&self, jogo: &MegaSena) -> bool {
        let mask = jogo.bitmask();
        let tol = self.tolerancia as u32;
        #[cfg(not(target_arch = "wasm32"))]
        {
            !self
                .historico_masks
                .par_iter()
                .any(|&h_mask| (mask & h_mask).count_ones() >= tol)
        }
        #[cfg(target_arch = "wasm32")]
        {
            !self
                .historico_masks
                .iter()
                .any(|&h_mask| (mask & h_mask).count_ones() >= tol)
        }
    }
}

// ─── Lotofácil Heuristics ────────────────────────────────────────────────────

pub struct SomaRangeLotofacil {
    pub min: u16,
    pub max: u16,
}

impl SomaRangeLotofacil {
    pub fn from_historico(historico: &[Lotofacil]) -> Self {
        let mut min: u16 = 270;
        let mut max: u16 = 120;
        for j in historico {
            let s = j.soma();
            if s < min {
                min = s;
            }
            if s > max {
                max = s;
            }
        }
        if min >= max {
            min = 150;
            max = 230;
        }
        Self { min, max }
    }
}

impl Heuristic<Lotofacil> for SomaRangeLotofacil {
    fn id(&self) -> &'static str {
        "lf_soma_range"
    }
    fn name(&self) -> &'static str {
        "Range de Soma"
    }
    fn description(&self) -> &'static str {
        "A soma dos 15 números deve estar dentro do intervalo histórico"
    }
    fn apply(&self, jogo: &Lotofacil) -> bool {
        let s = jogo.soma();
        s >= self.min && s <= self.max
    }
}

pub struct ParidadeLotofacil;

impl Heuristic<Lotofacil> for ParidadeLotofacil {
    fn id(&self) -> &'static str {
        "lf_paridade"
    }
    fn name(&self) -> &'static str {
        "Paridade Balanceada"
    }
    fn description(&self) -> &'static str {
        "Entre 6 e 9 números pares nos 15 sorteados (1-25)"
    }
    fn apply(&self, jogo: &Lotofacil) -> bool {
        let pares = jogo.pares();
        (6..=9).contains(&pares)
    }
}

pub struct ConsecutivosLotofacil {
    pub max_seq: usize,
}

impl Heuristic<Lotofacil> for ConsecutivosLotofacil {
    fn id(&self) -> &'static str {
        "lf_consecutivos"
    }
    fn name(&self) -> &'static str {
        "Limite de Consecutivos"
    }
    fn description(&self) -> &'static str {
        "Máximo de 4 números consecutivos na sequência de 15"
    }
    fn apply(&self, jogo: &Lotofacil) -> bool {
        let v = &jogo.bolas;
        let mut seq = 1usize;
        for i in 1..15 {
            if v[i] == v[i - 1] + 1 {
                seq += 1;
                if seq > self.max_seq {
                    return false;
                }
            } else {
                seq = 1;
            }
        }
        true
    }
}

pub struct ColisaoHistoricoLotofacil {
    pub tolerancia: u8,
    pub historico_masks: Vec<u32>,
}

impl ColisaoHistoricoLotofacil {
    pub fn new(tolerancia: u8, historico: &[Lotofacil]) -> Self {
        let historico_masks = historico.iter().map(|h| h.bitmask()).collect();
        Self {
            tolerancia,
            historico_masks,
        }
    }
}

impl Heuristic<Lotofacil> for ColisaoHistoricoLotofacil {
    fn id(&self) -> &'static str {
        "lf_colisao_historico"
    }
    fn name(&self) -> &'static str {
        "Anti-Colisão com Histórico"
    }
    fn description(&self) -> &'static str {
        "Rejeita sequências com N ou mais números que já caíram juntos na história"
    }
    fn apply(&self, jogo: &Lotofacil) -> bool {
        let mask = jogo.bitmask();
        let tol = self.tolerancia as u32;
        #[cfg(not(target_arch = "wasm32"))]
        {
            !self
                .historico_masks
                .par_iter()
                .any(|&h_mask| (mask & h_mask).count_ones() >= tol)
        }
        #[cfg(target_arch = "wasm32")]
        {
            !self
                .historico_masks
                .iter()
                .any(|&h_mask| (mask & h_mask).count_ones() >= tol)
        }
    }
}

// ─── Pipeline Builders & Metadata ────────────────────────────────────────────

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

pub fn build_mega_sena_pipeline(
    historico: &[MegaSena],
    configs: Option<&[HeuristicConfig]>,
) -> HeuristicPipeline<MegaSena> {
    let tol = tolerancia_from(configs, "colisao_historico", 5);
    let heuristics: Vec<(bool, Box<dyn Heuristic<MegaSena>>)> = vec![
        (is_enabled(configs, "soma_range", true), Box::new(SomaRangeMegaSena::from_historico(historico))),
        (is_enabled(configs, "paridade", true), Box::new(ParidadeMegaSena)),
        (is_enabled(configs, "distribuicao_dezenas", true), Box::new(DistribuicaoDezenasMS)),
        (is_enabled(configs, "consecutivos", true), Box::new(ConsecutivosMegaSena)),
        (is_enabled(configs, "range_minimo", true), Box::new(RangeMinimoMegaSena)),
        (is_enabled(configs, "balanceamento_baixo_alto", true), Box::new(BalanceamentoBaixoAltoMS)),
        (is_enabled(configs, "colisao_historico", true), Box::new(ColisaoHistoricoMegaSena::new(tol, historico))),
    ];
    HeuristicPipeline::new(heuristics)
}

pub fn build_lotofacil_pipeline(
    historico: &[Lotofacil],
    configs: Option<&[HeuristicConfig]>,
) -> HeuristicPipeline<Lotofacil> {
    let tol = tolerancia_from(configs, "lf_colisao_historico", 14);
    let heuristics: Vec<(bool, Box<dyn Heuristic<Lotofacil>>)> = vec![
        (is_enabled(configs, "lf_soma_range", true), Box::new(SomaRangeLotofacil::from_historico(historico))),
        (is_enabled(configs, "lf_paridade", true), Box::new(ParidadeLotofacil)),
        (is_enabled(configs, "lf_consecutivos", true), Box::new(ConsecutivosLotofacil { max_seq: 4 })),
        (is_enabled(configs, "lf_colisao_historico", true), Box::new(ColisaoHistoricoLotofacil::new(tol, historico))),
    ];
    HeuristicPipeline::new(heuristics)
}

pub fn mega_sena_heuristic_infos() -> Vec<HeuristicInfo> {
    vec![
        HeuristicInfo {
            id: "soma_range".into(),
            name: "Range de Soma".into(),
            description: "A soma dos 6 números deve estar dentro do intervalo histórico".into(),
            enabled: true,
            tolerancia_padrao: None,
        },
        HeuristicInfo {
            id: "paridade".into(),
            name: "Paridade Balanceada".into(),
            description: "Entre 2 e 4 números pares nos 6 sorteados".into(),
            enabled: true,
            tolerancia_padrao: None,
        },
        HeuristicInfo {
            id: "distribuicao_dezenas".into(),
            name: "Distribuição por Dezenas".into(),
            description: "Números distribuídos em pelo menos 4 das 6 faixas de 10".into(),
            enabled: true,
            tolerancia_padrao: None,
        },
        HeuristicInfo {
            id: "consecutivos".into(),
            name: "Limite de Consecutivos".into(),
            description: "Máximo de 2 números consecutivos".into(),
            enabled: true,
            tolerancia_padrao: None,
        },
        HeuristicInfo {
            id: "range_minimo".into(),
            name: "Range Mínimo".into(),
            description: "Diferença entre maior e menor > 25".into(),
            enabled: true,
            tolerancia_padrao: None,
        },
        HeuristicInfo {
            id: "balanceamento_baixo_alto".into(),
            name: "Balanceamento Baixo/Alto".into(),
            description: "Entre 2 e 4 números ≤ 30".into(),
            enabled: true,
            tolerancia_padrao: None,
        },
        HeuristicInfo {
            id: "colisao_historico".into(),
            name: "Anti-Colisão com Histórico".into(),
            description: "Rejeita se N+ números já caíram juntos no histórico".into(),
            enabled: true,
            tolerancia_padrao: Some(5),
        },
    ]
}

pub fn lotofacil_heuristic_infos() -> Vec<HeuristicInfo> {
    vec![
        HeuristicInfo {
            id: "lf_soma_range".into(),
            name: "Range de Soma".into(),
            description: "A soma dos 15 números deve estar dentro do intervalo histórico".into(),
            enabled: true,
            tolerancia_padrao: None,
        },
        HeuristicInfo {
            id: "lf_paridade".into(),
            name: "Paridade Balanceada".into(),
            description: "Entre 6 e 9 números pares nos 15 sorteados".into(),
            enabled: true,
            tolerancia_padrao: None,
        },
        HeuristicInfo {
            id: "lf_consecutivos".into(),
            name: "Limite de Consecutivos".into(),
            description: "Máximo de 4 números consecutivos na sequência".into(),
            enabled: true,
            tolerancia_padrao: None,
        },
        HeuristicInfo {
            id: "lf_colisao_historico".into(),
            name: "Anti-Colisão com Histórico".into(),
            description: "Rejeita se N+ números já caíram juntos no histórico".into(),
            enabled: true,
            tolerancia_padrao: Some(14),
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mega_sena_heuristics_reject_and_accept_boundaries() {
        let hist = vec![MegaSena::from_slice(&[5, 12, 23, 34, 45, 56]).unwrap()];
        let pipe = build_mega_sena_pipeline(&hist, None);
        assert!(!pipe.run(&hist[0]));
        let consec = MegaSena::from_slice(&[10, 11, 12, 25, 40, 55]).unwrap();
        assert!(!pipe.run(&consec));
        let valid = MegaSena::from_slice(&[4, 15, 22, 33, 47, 58]).unwrap();
        assert!(pipe.run(&valid));
        let eval = pipe.evaluate(&valid);
        assert_eq!(eval.len(), 7);
        assert!(eval.iter().all(|c| c.passed));
    }

    #[test]
    fn lotofacil_heuristics_accept_valid_and_reject_collision() {
        let hist = vec![Lotofacil::from_slice(&[1, 2, 3, 5, 7, 9, 10, 12, 14, 16, 18, 19, 21, 23, 25]).unwrap()];
        let pipe = build_lotofacil_pipeline(&hist, None);
        assert!(!pipe.run(&hist[0]));
        let valid = Lotofacil::from_slice(&[1, 2, 4, 6, 7, 9, 11, 12, 14, 16, 17, 19, 20, 22, 24]).unwrap();
        assert!(pipe.run(&valid));
        let eval = pipe.evaluate(&valid);
        assert_eq!(eval.len(), 4);
        assert!(eval.iter().all(|c| c.passed));
    }
}
