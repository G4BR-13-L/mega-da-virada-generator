use loteria_core::combinatorics::{desdobrar_lotofacil, desdobrar_mega_sena};
use loteria_core::generator::{generate_lotofacil, generate_mega_sena};
use loteria_core::heuristics::{
    HeuristicConfig, SomaRangeLotofacil, SomaRangeMegaSena, lotofacil_heuristic_infos,
    mega_sena_heuristic_infos,
};
use loteria_core::model::{DrawRecord, Lotofacil, MegaSena};
use loteria_core::search::{SearchFilter, search_lotofacil, search_mega_sena};
use loteria_core::verifier::{verify_lotofacil, verify_mega_sena};
use serde::Serialize;
use wasm_bindgen::prelude::*;

#[derive(Debug, Clone, Serialize)]
pub struct ModalityStats {
    pub total_concursos: usize,
    pub ultimo_concurso: u32,
    pub ultima_data: String,
    pub soma_min: u16,
    pub soma_max: u16,
}

#[wasm_bindgen]
pub struct LoteriaEngine {
    mega_sena: Vec<MegaSena>,
    lotofacil: Vec<Lotofacil>,
}

fn to_js<T: Serialize>(value: &T) -> Result<JsValue, JsValue> {
    let serializer = serde_wasm_bindgen::Serializer::json_compatible();
    value
        .serialize(&serializer)
        .map_err(|e| JsValue::from_str(&e.to_string()))
}

fn parse_configs(configs: JsValue) -> Result<Option<Vec<HeuristicConfig>>, JsValue> {
    if configs.is_null() || configs.is_undefined() {
        return Ok(None);
    }
    let parsed: Vec<HeuristicConfig> = serde_wasm_bindgen::from_value(configs)
        .map_err(|e| JsValue::from_str(&format!("Configuração de heurísticas inválida: {e}")))?;
    Ok(Some(parsed))
}

#[wasm_bindgen]
impl LoteriaEngine {
    #[wasm_bindgen(constructor)]
    pub fn new(mega_json: &str, lf_json: &str) -> Result<LoteriaEngine, JsValue> {
        let mega_records: Vec<DrawRecord> = serde_json::from_str(mega_json)
            .map_err(|e| JsValue::from_str(&format!("Erro ao ler JSON Mega-Sena: {e}")))?;
        let lf_records: Vec<DrawRecord> = serde_json::from_str(lf_json)
            .map_err(|e| JsValue::from_str(&format!("Erro ao ler JSON Lotofácil: {e}")))?;

        let mut mega_sena = Vec::with_capacity(mega_records.len());
        for rec in &mega_records {
            if let Ok(m) = MegaSena::from_draw_record(rec) {
                mega_sena.push(m);
            }
        }

        let mut lotofacil = Vec::with_capacity(lf_records.len());
        for rec in &lf_records {
            if let Ok(l) = Lotofacil::from_draw_record(rec) {
                lotofacil.push(l);
            }
        }

        Ok(Self {
            mega_sena,
            lotofacil,
        })
    }

    pub fn listar_heuristicas(&self, modalidade: &str) -> Result<JsValue, JsValue> {
        match modalidade {
            "mega-sena" => to_js(&mega_sena_heuristic_infos()),
            "lotofacil" => to_js(&lotofacil_heuristic_infos()),
            _ => Err(JsValue::from_str("Modalidade inválida. Use 'mega-sena' ou 'lotofacil'.")),
        }
    }

    pub fn estatisticas(&self, modalidade: &str) -> Result<JsValue, JsValue> {
        match modalidade {
            "mega-sena" => {
                let range = SomaRangeMegaSena::from_historico(&self.mega_sena);
                let last = self.mega_sena.last();
                to_js(&ModalityStats {
                    total_concursos: self.mega_sena.len(),
                    ultimo_concurso: last.map(|d| d.concurso).unwrap_or(0),
                    ultima_data: last.map(|d| d.data.clone()).unwrap_or_default(),
                    soma_min: range.min,
                    soma_max: range.max,
                })
            }
            "lotofacil" => {
                let range = SomaRangeLotofacil::from_historico(&self.lotofacil);
                let last = self.lotofacil.last();
                to_js(&ModalityStats {
                    total_concursos: self.lotofacil.len(),
                    ultimo_concurso: last.map(|d| d.concurso).unwrap_or(0),
                    ultima_data: last.map(|d| d.data.clone()).unwrap_or_default(),
                    soma_min: range.min,
                    soma_max: range.max,
                })
            }
            _ => Err(JsValue::from_str("Modalidade inválida.")),
        }
    }

    pub fn gerar_jogos(
        &self,
        modalidade: &str,
        quantidade: usize,
        configs: JsValue,
    ) -> Result<JsValue, JsValue> {
        let cfgs = parse_configs(configs)?;
        let res = match modalidade {
            "mega-sena" => generate_mega_sena(&self.mega_sena, quantidade, cfgs.as_deref()),
            "lotofacil" => generate_lotofacil(&self.lotofacil, quantidade, cfgs.as_deref()),
            _ => Err("Modalidade inválida.".into()),
        }
        .map_err(|e| JsValue::from_str(&e))?;
        to_js(&res)
    }

    pub fn verificar_jogo(
        &self,
        modalidade: &str,
        numeros: &[u8],
        configs: JsValue,
    ) -> Result<JsValue, JsValue> {
        let cfgs = parse_configs(configs)?;
        let res = match modalidade {
            "mega-sena" => verify_mega_sena(&self.mega_sena, numeros, cfgs.as_deref()),
            "lotofacil" => verify_lotofacil(&self.lotofacil, numeros, cfgs.as_deref()),
            _ => Err("Modalidade inválida.".into()),
        }
        .map_err(|e| JsValue::from_str(&e))?;
        to_js(&res)
    }

    pub fn buscar_historico(&self, modalidade: &str, filtro: JsValue) -> Result<JsValue, JsValue> {
        let parsed: SearchFilter = if filtro.is_null() || filtro.is_undefined() {
            SearchFilter::default()
        } else {
            serde_wasm_bindgen::from_value(filtro)
                .map_err(|e| JsValue::from_str(&format!("Filtro de busca inválido: {e}")))?
        };
        let res = match modalidade {
            "mega-sena" => search_mega_sena(&self.mega_sena, &parsed),
            "lotofacil" => search_lotofacil(&self.lotofacil, &parsed),
            _ => return Err(JsValue::from_str("Modalidade inválida.")),
        };
        to_js(&res)
    }

    pub fn desdobrar_jogos(
        &self,
        modalidade: &str,
        numeros: &[u8],
        filtrar: bool,
        configs: JsValue,
    ) -> Result<JsValue, JsValue> {
        let cfgs = parse_configs(configs)?;
        let res = match modalidade {
            "mega-sena" => desdobrar_mega_sena(&self.mega_sena, numeros, filtrar, cfgs.as_deref()),
            "lotofacil" => desdobrar_lotofacil(&self.lotofacil, numeros, filtrar, cfgs.as_deref()),
            _ => Err("Modalidade inválida.".into()),
        }
        .map_err(|e| JsValue::from_str(&e))?;
        to_js(&res)
    }
}
