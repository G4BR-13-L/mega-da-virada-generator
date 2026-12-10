use rayon::prelude::*;
use log::warn;

use super::generator::MegaSenaGenerator;
use crate::domain::{heuristics::HeuristicPipeline, mega_sena::MegaSena};

pub struct MegaSenaService<G: MegaSenaGenerator + Sync + Send> {
    pub generator: G,
    pub pipeline: HeuristicPipeline<MegaSena>,
}

impl<G: MegaSenaGenerator + Sync + Send> MegaSenaService<G> {
    pub fn gerar_jogos(&self, quantidade: u8, historico: &[MegaSena]) -> Vec<MegaSena> {
        let mut jogos: Vec<MegaSena> = Vec::new();
        let mut tentativas = 0;
        let max_tentativas = 100; // Máximo de 1.000.000 de tentativas

        while jogos.len() < quantidade as usize && tentativas < max_tentativas {
            tentativas += 1;
            let mut novos: Vec<MegaSena> = (0..10_000)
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
