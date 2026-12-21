use anyhow::{anyhow, Context, Result};
use calamine::{open_workbook, Data, Reader, Xlsx};
use rusqlite::{params, Connection, OptionalExtension};
use std::fs;
use std::path::{Path, PathBuf};

const DB_PATH: &str = "mega_sena.db";

pub fn bootstrap_lotofacil_data() -> Result<()> {
    let mut conn = Connection::open(DB_PATH)?;
    println!("Conectado ao SQLite em {}", DB_PATH);

    if lotofacil_table_has_data(&conn)? {
        println!("Tabela t_lotofacil já possui dados — pulando ingestão.");
        return Ok(());
    }

    let xlsx_path = match find_xlsx_file(&["loto", "lotofacil", "loto_facil"]) {
        Some(path) => path,
        None => {
            println!("Nenhum arquivo XLSX contendo 'loto' no nome foi encontrado — pulando ingestão da Lotofácil.");
            return Ok(());
        }
    };

    println!("Iniciando ingestão da Lotofácil de '{}'", xlsx_path.display());
    ingest_lotofacil_xlsx(&mut conn, &xlsx_path)?;
    Ok(())
}

pub fn lotofacil_table_has_data(conn: &Connection) -> Result<bool, rusqlite::Error> {
    let exists: Option<i32> = conn
        .query_row("SELECT id FROM t_lotofacil LIMIT 1", [], |row| row.get(0))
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

/// Lê o XLSX da Lotofácil (formato asloterias.com.br) e insere em t_lotofacil.
///
/// Estrutura esperada nas colunas (primeira linha = cabeçalho ignorado):
///   [0] Concurso | [1] Data | [2..16] Bola1..Bola15
fn ingest_lotofacil_xlsx(conn: &mut Connection, path: &Path) -> Result<()> {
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
        if row_idx == 0 || row.len() < 17 {
            skipped += 1;
            continue;
        }

        let concurso = cell_to_i64(&row[0]).unwrap_or(0);
        if concurso == 0 {
            skipped += 1;
            continue;
        }

        let data = cell_to_string(&row[1]);
        let bolas: Vec<i64> = (2..17)
            .map(|i| cell_to_i64(&row[i]).unwrap_or(0))
            .collect();

        if bolas.iter().any(|&b| b == 0) {
            eprintln!("Linha {} ignorada — bola inválida: {:?}", row_idx + 1, bolas);
            skipped += 1;
            continue;
        }

        tx.execute(
            "INSERT INTO t_lotofacil
                (concurso, data,
                 bola_1,  bola_2,  bola_3,  bola_4,  bola_5,
                 bola_6,  bola_7,  bola_8,  bola_9,  bola_10,
                 bola_11, bola_12, bola_13, bola_14, bola_15)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17)",
            params![
                concurso, data,
                bolas[0],  bolas[1],  bolas[2],  bolas[3],  bolas[4],
                bolas[5],  bolas[6],  bolas[7],  bolas[8],  bolas[9],
                bolas[10], bolas[11], bolas[12], bolas[13], bolas[14],
            ],
        )?;
        inserted += 1;
    }

    tx.commit()?;
    println!(
        "Ingestão Lotofácil concluída. {} inseridas, {} ignoradas.",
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
