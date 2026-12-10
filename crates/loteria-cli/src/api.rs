//! Handlers HTTP (axum) — endpoints REST da aplicação.

use std::sync::{Arc, Mutex};

use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use tower_http::cors::{Any, CorsLayer};

use crate::{
    application::{
        generator::RandomMegaSenaGenerator,
        lotofacil_generator::RandomLotofacilGenerator,
        lotofacil_service::LotofacilService,
        service::MegaSenaService,
    },
    domain::{
        heuristics::{
            build_lotofacil_pipeline, build_mega_sena_pipeline, lotofacil_heuristic_infos,
            mega_sena_heuristic_infos, HeuristicConfig, HeuristicInfo,
        },
        lotofacil::Lotofacil,
        mega_sena::MegaSena,
    },
    infraestructure::{lotofacil_repository, repository},
};

// ─── Tipo do estado compartilhado ─────────────────────────────────────────────

pub type AppState = Arc<Mutex<Connection>>;

// ─── Helpers de erro ──────────────────────────────────────────────────────────

pub struct AppError(anyhow::Error);

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        (StatusCode::INTERNAL_SERVER_ERROR, self.0.to_string()).into_response()
    }
}

impl<E: Into<anyhow::Error>> From<E> for AppError {
    fn from(e: E) -> Self { AppError(e.into()) }
}

pub type R<T> = Result<Json<T>, AppError>;

// ─── DTOs ─────────────────────────────────────────────────────────────────────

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

#[derive(Debug, Deserialize)]
pub struct HistoricoQuery {
    pub concurso: Option<i64>,
}

// ─── Router Factory ───────────────────────────────────────────────────────────

pub fn create_router(state: AppState) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    Router::new()
        .route("/api/heuristicas/mega-sena", get(get_heuristicas_mega_sena))
        .route("/api/heuristicas/lotofacil", get(get_heuristicas_lotofacil))
        .route("/api/gerar/mega-sena", post(gerar_mega_sena))
        .route("/api/gerar/lotofacil", post(gerar_lotofacil))
        .route("/api/historico/mega-sena", get(get_historico_mega_sena))
        .route("/api/historico/lotofacil", get(get_historico_lotofacil))
        .route("/api/estatisticas/mega-sena", get(get_estatisticas_mega_sena))
        .route("/api/estatisticas/lotofacil", get(get_estatisticas_lotofacil))
        .layer(cors)
        .with_state(state)
}

// ─── Handlers ─────────────────────────────────────────────────────────────────

pub async fn get_heuristicas_mega_sena() -> Json<Vec<HeuristicInfo>> {
    Json(mega_sena_heuristic_infos())
}

pub async fn get_heuristicas_lotofacil() -> Json<Vec<HeuristicInfo>> {
    Json(lotofacil_heuristic_infos())
}

pub async fn gerar_mega_sena(
    State(db): State<AppState>,
    Json(config): Json<GeneracaoConfig>,
) -> R<Vec<JogoDto>> {
    let historico = {
        let conn = db.lock().unwrap();
        repository::listar_historico(&conn)?
    };

    let pipeline = build_mega_sena_pipeline(&historico, Some(&config.heuristicas));
    let service  = MegaSenaService { generator: RandomMegaSenaGenerator, pipeline };
    let jogos    = service.gerar_jogos(config.quantidade, &historico);

    let dtos: Vec<JogoDto> = jogos.iter().map(|j| JogoDto {
        numeros: j.numeros_ordenados(),
        soma: j.soma(),
    }).collect();

    {
        let mut conn = db.lock().unwrap();
        for jogo in &jogos {
            repository::save(&mut conn, jogo)?;
        }
    }

    Ok(Json(dtos))
}

pub async fn gerar_lotofacil(
    State(db): State<AppState>,
    Json(config): Json<GeneracaoConfig>,
) -> R<Vec<JogoDto>> {
    let historico = {
        let conn = db.lock().unwrap();
        lotofacil_repository::listar_historico_lotofacil(&conn)?
    };

    let pipeline = build_lotofacil_pipeline(&historico, Some(&config.heuristicas));
    let service  = LotofacilService { generator: RandomLotofacilGenerator, pipeline };
    let jogos    = service.gerar_jogos(config.quantidade, &historico);

    let dtos: Vec<JogoDto> = jogos.iter().map(|j| JogoDto {
        numeros: j.numeros_ordenados(),
        soma: j.soma(),
    }).collect();

    {
        let mut conn = db.lock().unwrap();
        for jogo in &jogos {
            lotofacil_repository::save_lotofacil(&mut conn, jogo)?;
        }
    }

    Ok(Json(dtos))
}

pub async fn get_historico_mega_sena(
    State(db): State<AppState>,
    Query(params): Query<HistoricoQuery>,
) -> R<Vec<MegaSena>> {
    let conn = db.lock().unwrap();
    if let Some(c) = params.concurso {
        let item = repository::buscar_por_concurso(&conn, c)?;
        Ok(Json(item.into_iter().collect()))
    } else {
        let list = repository::listar_historico(&conn)?;
        Ok(Json(list))
    }
}

pub async fn get_historico_lotofacil(
    State(db): State<AppState>,
    Query(params): Query<HistoricoQuery>,
) -> R<Vec<Lotofacil>> {
    let conn = db.lock().unwrap();
    if let Some(c) = params.concurso {
        let item = lotofacil_repository::buscar_lotofacil_por_concurso(&conn, c)?;
        Ok(Json(item.into_iter().collect()))
    } else {
        let list = lotofacil_repository::listar_historico_lotofacil(&conn)?;
        Ok(Json(list))
    }
}

pub async fn get_estatisticas_mega_sena(State(db): State<AppState>) -> R<EstatisticasDto> {
    let conn     = db.lock().unwrap();
    let historico = repository::listar_historico(&conn)?;
    let real: Vec<_> = historico.iter().filter(|j| !j.generated_by_rust).collect();

    if real.is_empty() {
        return Ok(Json(EstatisticasDto { total_historico: 0, soma_min: 0, soma_max: 0, soma_media: 0.0 }));
    }
    let somas: Vec<u16> = real.iter().map(|j| j.soma()).collect();
    Ok(Json(EstatisticasDto {
        total_historico: real.len(),
        soma_min: *somas.iter().min().unwrap(),
        soma_max: *somas.iter().max().unwrap(),
        soma_media: somas.iter().map(|&s| s as f64).sum::<f64>() / somas.len() as f64,
    }))
}

pub async fn get_estatisticas_lotofacil(State(db): State<AppState>) -> R<EstatisticasDto> {
    let conn     = db.lock().unwrap();
    let historico = lotofacil_repository::listar_historico_lotofacil(&conn)?;
    let real: Vec<_> = historico.iter().filter(|j| !j.generated_by_rust).collect();

    if real.is_empty() {
        return Ok(Json(EstatisticasDto { total_historico: 0, soma_min: 0, soma_max: 0, soma_media: 0.0 }));
    }
    let somas: Vec<u16> = real.iter().map(|j| j.soma()).collect();
    Ok(Json(EstatisticasDto {
        total_historico: real.len(),
        soma_min: *somas.iter().min().unwrap(),
        soma_max: *somas.iter().max().unwrap(),
        soma_media: somas.iter().map(|&s| s as f64).sum::<f64>() / somas.len() as f64,
    }))
}
