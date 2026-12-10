use anyhow::{anyhow, Context, Result};
use calamine::{open_workbook, Data, Reader, Xlsx};
use rusqlite::{params, Connection, OptionalExtension};
use std::fs;
use std::path::{Path, PathBuf};

const DB_PATH: &str = "mega_sena.db";

pub fn bootstrap_mega_sena_data() -> Result<()> {
    let mut conn = Connection::open(DB_PATH)?;
    println!("Conectado ao SQLite em {}", DB_PATH);

    if mega_sena_table_has_data(&conn)? {
        println!("Tabela t_mega_sena já possui dados — pulando ingestão.");
        return Ok(());
    }

    let xlsx_path = match find_xlsx_file(&["mega", "megasena", "mega_sena"]) {
        Some(path) => path,
        None => {
            println!("Nenhum arquivo XLSX contendo 'mega' no nome foi encontrado — pulando ingestão da Mega-Sena.");
            return Ok(());
        }
    };

    println!("Iniciando ingestão da Mega-Sena a partir de '{}'", xlsx_path.display());
    ingest_mega_sena_xlsx(&mut conn, &xlsx_path)?;
    Ok(())
}

/// Alias para manter compatibilidade com chamadas legadas
pub fn bootstrap_mega_sena_data_from_csv() -> Result<()> {
    bootstrap_mega_sena_data()
}

pub fn mega_sena_table_has_data(conn: &Connection) -> Result<bool, rusqlite::Error> {
    let exists: Option<i32> = conn
        .query_row("SELECT id FROM t_mega_sena LIMIT 1", [], |row| row.get(0))
        .optional()?;
    Ok(exists.is_some())
}

/// Procura dinamicamente por um arquivo .xlsx no diretório atual ou em ./data_dump
/// cujo nome contenha qualquer uma das palavras-chave especificadas.
fn find_xlsx_file(keywords: &[&str]) -> Option<PathBuf> {
    let search_dirs = [Path::new("./"), Path::new("./data_dump")];
    for dir in search_dirs {
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if let Some(ext) = path.extension() {
                    if ext.to_string_lossy().eq_ignore_ascii_case("xlsx") {
                        if let Some(file_name) = path.file_name() {
                            let name_lower = file_name.to_string_lossy().to_lowercase();
                            if keywords.iter().any(|k| name_lower.contains(k)) {
                                return Some(path);
                            }
                        }
                    }
                }
            }
        }
    }
    None
}

/// Lê o XLSX da Mega-Sena (formato asloterias.com.br) e insere em t_mega_sena.
///
/// Estrutura esperada nas colunas (primeira linha = cabeçalho ignorado):
///   [0] Concurso | [1] Data | [2..7] Bola1..Bola6
fn ingest_mega_sena_xlsx(conn: &mut Connection, path: &Path) -> Result<()> {
    let mut workbook: Xlsx<_> =
        open_workbook(path).with_context(|| format!("Falha ao abrir XLSX: {:?}", path))?;

    let sheet_name = workbook
        .sheet_names()
        .first()
        .cloned()
        .ok_or_else(|| anyhow!("XLSX sem planilhas"))?;

    let range = workbook
        .worksheet_range(&sheet_name)
        .with_context(|| format!("Falha ao abrir planilha '{}'", sheet_name))?;

    println!(
        "Planilha '{}' encontrada. Dimensões: {:?}",
        sheet_name,
        range.get_size()
    );

    let tx = conn.transaction()?;
    let mut inserted = 0usize;
    let mut skipped = 0usize;

    for (row_idx, row) in range.rows().enumerate() {
        if row_idx == 0 || row.len() < 8 {
            skipped += 1;
            continue;
        }

        let concurso = cell_to_i64(&row[0]).unwrap_or(0);
        if concurso == 0 {
            skipped += 1;
            continue;
        }

        let data = cell_to_string(&row[1]);
        let bolas: Vec<i64> = (2..8)
            .map(|i| cell_to_i64(&row[i]).unwrap_or(0))
            .collect();

        if bolas.iter().any(|&b| b == 0) {
            eprintln!("Linha {} ignorada — bola inválida: {:?}", row_idx + 1, bolas);
            skipped += 1;
            continue;
        }

        tx.execute(
            "INSERT INTO t_mega_sena
                (concurso, data,
                 bola_1, bola_2, bola_3,
                 bola_4, bola_5, bola_6)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                concurso, data,
                bolas[0], bolas[1], bolas[2],
                bolas[3], bolas[4], bolas[5],
            ],
        )?;
        inserted += 1;
    }

    tx.commit()?;
    println!(
        "Ingestão Mega-Sena concluída. {} inseridas, {} ignoradas.",
        inserted, skipped
    );
    Ok(())
}

// ─── Helpers ──────────────────────────────────────────────────────────────────

fn cell_to_i64(cell: &Data) -> Option<i64> {
    match cell {
        Data::Int(i)    => Some(*i),
        Data::Float(f)  => Some(*f as i64),
        Data::String(s) => s.trim().parse().ok(),
        _ => None,
    }
}

fn cell_to_string(cell: &Data) -> String {
    match cell {
        Data::String(s)      => s.trim().to_string(),
        Data::Int(i)         => i.to_string(),
        Data::Float(f)       => f.to_string(),
        Data::DateTime(dt)   => dt.to_string(),
        Data::DateTimeIso(s) => s.clone(),
        _ => String::new(),
    }
}
