// src/bin/cli.rs — Interface de Linha de Comando (CLI)

use anyhow::Result;
use clap::{Parser, ValueEnum};
use log::info;
use rusqlite::Connection;

use mega_da_virada_generator::{
    application::{
        generator::RandomMegaSenaGenerator,
        lotofacil_generator::RandomLotofacilGenerator,
        lotofacil_service::LotofacilService,
        service::MegaSenaService,
    },
    domain::heuristics::{
        build_lotofacil_pipeline, build_mega_sena_pipeline, HeuristicConfig,
    },
    infraestructure::{
        lotofacil_bootstrap, lotofacil_repository, mega_sena_bootstrap,
        migrations::run_migrations, repository,
    },
};

const DB_PATH: &str = "mega_sena.db";

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum Modalidade {
    #[value(alias = "mega", alias = "megasena")]
    MegaSena,
    #[value(alias = "loto", alias = "lotofacil")]
    Lotofacil,
}

/// Gerador Inteligente da Mega-Sena e Lotofácil baseado em estatísticas e heurísticas.
#[derive(Parser, Debug)]
#[command(
    name = "cli",
    author = "Mega da Virada Generator",
    version = "0.1.0",
    about = "Utilitário CLI para geração de jogos e consulta de histórico das Loterias Caixa",
    long_about = "Permite gerar combinações otimizadas para Mega-Sena e Lotofácil aplicando pipelines de heurísticas (soma, paridade, consecutivos, anti-colisão com histórico), além de permitir consulta a concursos passados."
)]
struct Cli {
    /// Modalidade de jogo a ser processada
    #[arg(short = 'm', long = "modalidade", value_enum, default_value_t = Modalidade::MegaSena)]
    modalidade: Modalidade,

    /// Quantidade de jogos a serem gerados
    #[arg(short = 'q', long = "quantidade", default_value_t = 10)]
    quantidade: u8,

    /// Quantidade máxima de números repetidos em relação a sorteios históricos (Tolerância de Colisão).
    /// Padrão: 5 para Mega-Sena (rejeita Quina/Sena repetidas), 14 para Lotofácil.
    #[arg(short = 't', long = "tolerancia")]
    tolerancia: Option<u8>,


    /// IDs de heurísticas a serem DESATIVADAS durante a geração (pode ser usado múltiplas vezes)
    #[arg(short = 'd', long = "desativar-heuristica")]
    desativar_heuristicas: Vec<String>,

    /// Consultar resultado de um concurso específico no histórico
    #[arg(short = 'c', long = "consultar")]
    consultar: Option<i64>,
}

fn main() -> Result<()> {
    env_logger::init();
    let cli = Cli::parse();

    let mut conn = Connection::open(DB_PATH)?;

    run_migrations().unwrap_or_else(|e| panic!("Migrations falhou: {}", e));
    mega_sena_bootstrap::bootstrap_mega_sena_data_from_csv()
        .unwrap_or_else(|e| panic!("Bootstrap Mega-Sena falhou: {}", e));
    lotofacil_bootstrap::bootstrap_lotofacil_data()
        .unwrap_or_else(|e| eprintln!("Bootstrap Lotofácil falhou (ignorando): {}", e));

    // Se o usuário solicitou consulta de histórico
    if let Some(concurso) = cli.consultar {
        match cli.modalidade {
            Modalidade::MegaSena => {
                println!("\n🔍 Consultando Mega-Sena concurso #{}", concurso);
                if let Some(jogo) = repository::buscar_por_concurso(&conn, concurso)? {
                    println!("Data: {}", jogo.data);
                    println!("Números: {:?}", jogo.numeros_ordenados());
                    println!("Soma: {}", jogo.soma());
                } else {
                    println!("❌ Concurso #{} não encontrado no histórico da Mega-Sena.", concurso);
                }
            }
            Modalidade::Lotofacil => {
                println!("\n🔍 Consultando Lotofácil concurso #{}", concurso);
                if let Some(jogo) = lotofacil_repository::buscar_lotofacil_por_concurso(&conn, concurso)? {
                    println!("Data: {}", jogo.data);
                    println!("Números: {:?}", jogo.numeros_ordenados());
                    println!("Soma: {}", jogo.soma());
                } else {
                    println!("❌ Concurso #{} não encontrado no histórico da Lotofácil.", concurso);
                }
            }
        }
        return Ok(());
    }

    // Processamento de geração
    match cli.modalidade {
        Modalidade::MegaSena => {
            info!("Gerando {} jogo(s) da Mega-Sena...", cli.quantidade);
            let historico_ms = repository::listar_historico(&conn)?;
            
            let tol = cli.tolerancia.unwrap_or(5);
            let configs = build_configs_ms(tol, &cli.desativar_heuristicas);
            let pipeline_ms = build_mega_sena_pipeline(&historico_ms, Some(&configs));
            let service_ms  = MegaSenaService { generator: RandomMegaSenaGenerator, pipeline: pipeline_ms };
            let jogos_ms    = service_ms.gerar_jogos(cli.quantidade, &historico_ms);

            println!("\n━━━━━━━━ MEGA-SENA ({} JOGO(S)) ━━━━━━━━", jogos_ms.len());
            for (idx, jogo) in jogos_ms.iter().enumerate() {
                repository::save(&mut conn, jogo)?;
                println!("Jogo #{:02}: {:?} | Soma: {}", idx + 1, jogo.numeros_ordenados(), jogo.soma());
            }
        }
        Modalidade::Lotofacil => {
            info!("Gerando {} jogo(s) da Lotofácil...", cli.quantidade);
            let historico_lf = lotofacil_repository::listar_historico_lotofacil(&conn)?;
            
            let tol = cli.tolerancia.unwrap_or(14);
            let configs = build_configs_lf(tol, &cli.desativar_heuristicas);
            let pipeline_lf = build_lotofacil_pipeline(&historico_lf, Some(&configs));
            let service_lf  = LotofacilService { generator: RandomLotofacilGenerator, pipeline: pipeline_lf };
            let jogos_lf    = service_lf.gerar_jogos(cli.quantidade, &historico_lf);


            println!("\n━━━━━━━━ LOTOFÁCIL ({} JOGO(S)) ━━━━━━━━", jogos_lf.len());
            for (idx, jogo) in jogos_lf.iter().enumerate() {
                lotofacil_repository::save_lotofacil(&mut conn, jogo)?;
                println!("Jogo #{:02}: {:?} | Soma: {}", idx + 1, jogo.numeros_ordenados(), jogo.soma());
            }
        }
    }

    Ok(())
}

fn build_configs_ms(tolerancia: u8, disabled: &[String]) -> Vec<HeuristicConfig> {
    let ids = [
        "soma_range",
        "paridade",
        "distribuicao_dezenas",
        "consecutivos",
        "range_minimo",
        "balanceamento_baixo_alto",
        "colisao_historico",
    ];

    ids.iter()
        .map(|&id| HeuristicConfig {
            id: id.to_string(),
            enabled: !disabled.contains(&id.to_string()),
            tolerancia: if id == "colisao_historico" { Some(tolerancia) } else { None },
        })
        .collect()
}

fn build_configs_lf(tolerancia: u8, disabled: &[String]) -> Vec<HeuristicConfig> {
    let ids = [
        "lf_soma_range",
        "lf_paridade",
        "lf_consecutivos",
        "lf_colisao_historico",
    ];

    ids.iter()
        .map(|&id| HeuristicConfig {
            id: id.to_string(),
            enabled: !disabled.contains(&id.to_string()),
            tolerancia: if id == "lf_colisao_historico" { Some(tolerancia) } else { None },
        })
        .collect()
}
