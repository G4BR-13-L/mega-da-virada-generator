// src/bin/api.rs — Servidor Web HTTP (Axum)

use std::sync::{Arc, Mutex};
use std::env;
use anyhow::Result;
use log::info;
use rusqlite::Connection;
use tokio::net::TcpListener;

use mega_da_virada_generator::{
    api::create_router,
    infraestructure::{
        lotofacil_bootstrap, mega_sena_bootstrap, migrations::run_migrations,
    },
};

const DB_PATH: &str = "mega_sena.db";

#[tokio::main]
async fn main() -> Result<()> {
    env_logger::init();

    info!("Inicializando o banco de dados e executando bootstraps...");
    let conn = Connection::open(DB_PATH)?;

    run_migrations().unwrap_or_else(|e| panic!("Migrations falhou: {}", e));
    mega_sena_bootstrap::bootstrap_mega_sena_data_from_csv()
        .unwrap_or_else(|e| panic!("Bootstrap Mega-Sena falhou: {}", e));
    lotofacil_bootstrap::bootstrap_lotofacil_data()
        .unwrap_or_else(|e| eprintln!("Bootstrap Lotofácil falhou (ignorando): {}", e));

    let state = Arc::new(Mutex::new(conn));
    let app = create_router(state);

    let port = env::var("PORT").unwrap_or_else(|_| "3000".to_string());
    let addr = format!("0.0.0.0:{}", port);

    let listener = TcpListener::bind(&addr).await?;
    info!("🚀 Servidor HTTP rodando em http://{}", addr);

    axum::serve(listener, app).await?;

    Ok(())
}
