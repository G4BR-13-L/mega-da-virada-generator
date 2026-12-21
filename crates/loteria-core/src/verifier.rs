use serde::{Deserialize, Serialize};

use crate::heuristics::{
    HeuristicCheck, HeuristicConfig, build_lotofacil_pipeline, build_mega_sena_pipeline,
};
use crate::model::{DrawRecord, Lotofacil, MegaSena};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartialHitGroup {
    pub acertos: u8,
    pub total: usize,
    pub concursos: Vec<DrawRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerificationResult {
    pub numeros: Vec<u8>,
    pub soma: u16,
    pub pares: u8,
    pub impares: u8,
    pub ja_sorteado: Option<DrawRecord>,
    pub acertos_parciais: Vec<PartialHitGroup>,
    pub heuristicas: Vec<HeuristicCheck>,
}

pub fn verify_mega_sena(
    historico: &[MegaSena],
    numeros: &[u8],
    configs: Option<&[HeuristicConfig]>,
) -> Result<VerificationResult, String> {
    let jogo = MegaSena::from_slice(numeros)?;
    let mut ja_sorteado = None;
    let mut quinas = Vec::new();
    let mut quadras = Vec::new();

    for draw in historico.iter().rev() {
        let hits = jogo.intersecao(draw);
        match hits {
            6 if ja_sorteado.is_none() => ja_sorteado = Some(draw.to_draw_record()),
            5 => quinas.push(draw.to_draw_record()),
            4 => quadras.push(draw.to_draw_record()),
            _ => {}
        }
    }

    let acertos_parciais = vec![
        PartialHitGroup {
            acertos: 5,
            total: quinas.len(),
            concursos: quinas,
        },
        PartialHitGroup {
            acertos: 4,
            total: quadras.len(),
            concursos: quadras,
        },
    ];

    let pipeline = build_mega_sena_pipeline(historico, configs);
    let heuristicas = pipeline.evaluate(&jogo);
    let pares = jogo.pares();

    Ok(VerificationResult {
        numeros: jogo.bolas.to_vec(),
        soma: jogo.soma(),
        pares,
        impares: 6 - pares,
        ja_sorteado,
        acertos_parciais,
        heuristicas,
    })
}

pub fn verify_lotofacil(
    historico: &[Lotofacil],
    numeros: &[u8],
    configs: Option<&[HeuristicConfig]>,
) -> Result<VerificationResult, String> {
    let jogo = Lotofacil::from_slice(numeros)?;
    let mut ja_sorteado = None;
    let mut hits_14 = Vec::new();
    let mut hits_13 = Vec::new();
    let mut hits_12 = Vec::new();
    let mut hits_11 = Vec::new();

    for draw in historico.iter().rev() {
        let hits = jogo.intersecao(draw);
        match hits {
            15 if ja_sorteado.is_none() => ja_sorteado = Some(draw.to_draw_record()),
            14 => hits_14.push(draw.to_draw_record()),
            13 => hits_13.push(draw.to_draw_record()),
            12 => hits_12.push(draw.to_draw_record()),
            11 => hits_11.push(draw.to_draw_record()),
            _ => {}
        }
    }

    let acertos_parciais = vec![
        PartialHitGroup { acertos: 14, total: hits_14.len(), concursos: hits_14 },
        PartialHitGroup { acertos: 13, total: hits_13.len(), concursos: hits_13 },
        PartialHitGroup { acertos: 12, total: hits_12.len(), concursos: hits_12 },
        PartialHitGroup { acertos: 11, total: hits_11.len(), concursos: hits_11 },
    ];

    let pipeline = build_lotofacil_pipeline(historico, configs);
    let heuristicas = pipeline.evaluate(&jogo);
    let pares = jogo.pares();

    Ok(VerificationResult {
        numeros: jogo.bolas.to_vec(),
        soma: jogo.soma(),
        pares,
        impares: 15 - pares,
        ja_sorteado,
        acertos_parciais,
        heuristicas,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verifies_exact_and_partial_hits_mega_sena() {
        let hist = vec![
            MegaSena::from_sorted(1, "01/01/2000".into(), [1, 2, 3, 4, 5, 6]).unwrap(),
            MegaSena::from_sorted(2, "02/01/2000".into(), [1, 2, 3, 4, 5, 60]).unwrap(),
            MegaSena::from_sorted(3, "03/01/2000".into(), [1, 2, 3, 4, 50, 60]).unwrap(),
        ];
        let res = verify_mega_sena(&hist, &[1, 2, 3, 4, 5, 6], None).unwrap();
        assert_eq!(res.ja_sorteado.as_ref().unwrap().concurso, 1);
        assert_eq!(res.acertos_parciais.len(), 2);
        assert_eq!(res.acertos_parciais[0].acertos, 5);
        assert_eq!(res.acertos_parciais[0].total, 1);
        assert_eq!(res.acertos_parciais[1].acertos, 4);
        assert_eq!(res.acertos_parciais[1].total, 1);
        assert_eq!(res.heuristicas.len(), 7);
    }

    #[test]
    fn verifier_rejects_duplicate_and_out_of_range_numbers() {
        assert!(verify_mega_sena(&[], &[5, 5, 10, 20, 30, 40], None).is_err());
        assert!(verify_mega_sena(&[], &[0, 10, 20, 30, 40, 61], None).is_err());
        assert!(
            verify_lotofacil(&[], &[1, 1, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15], None)
                .is_err()
        );
    }

    #[test]
    fn verifies_exact_and_partial_hits_lotofacil() {
        let hist = vec![
            Lotofacil::from_sorted(
                10,
                "01/01/2020".into(),
                [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
            )
            .unwrap(),
            Lotofacil::from_sorted(
                11,
                "02/01/2020".into(),
                [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 25],
            )
            .unwrap(),
        ];
        let res = verify_lotofacil(
            &hist,
            &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
            None,
        )
        .unwrap();
        assert_eq!(res.ja_sorteado.as_ref().unwrap().concurso, 10);
        assert_eq!(res.acertos_parciais[0].acertos, 14);
        assert_eq!(res.acertos_parciais[0].total, 1);
        assert_eq!(res.heuristicas.len(), 4);
    }
}
