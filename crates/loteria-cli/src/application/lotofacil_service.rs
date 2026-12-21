use rayon::prelude::*;
use log::warn;

use crate::{
    application::lotofacil_generator::RandomLotofacilGenerator,
    domain::{heuristics::HeuristicPipeline, lotofacil::Lotofacil},
};

pub struct LotofacilService {
    pub generator: RandomLotofacilGenerator,
    pub pipeline: HeuristicPipeline<Lotofacil>,
}

impl LotofacilService {
    pub fn gerar_jogos(&self, quantidade: u8, historico: &[Lotofacil]) -> Vec<Lotofacil> {
        let mut jogos: Vec<Lotofacil> = Vec::new();
        let mut tentativas = 0;
        let max_tentativas = 100; // Máximo de 1.000.000 de tentativas

        while jogos.len() < quantidade as usize && tentativas < max_tentativas {
            tentativas += 1;
            let mut novos: Vec<Lotofacil> = (0..10_000)
                .into_par_iter()
                .map(|_| self.generator.generate())
                .filter(|j| self.pipeline.run(j, historico))
                .collect();

            jogos.append(&mut novos);
        }

        if jogos.len() < quantidade as usize {
            warn!(
                "Não foi possível gerar a quantidade total ({}) de jogos após {} tentativas. Retornando {} jogo(s).",
                quantidade, tentativas, jogos.len()
            );
        }

        jogos.truncate(quantidade as usize);
        jogos
    }
}
