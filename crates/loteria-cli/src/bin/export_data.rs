use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, anyhow};
use calamine::{Data, Reader, Xlsx, open_workbook};
use loteria_core::model::DrawRecord;

fn cell_to_u32(cell: &Data) -> Option<u32> {
    match cell {
        Data::Int(i) if *i > 0 => u32::try_from(*i).ok(),
        Data::Float(f) if *f > 0.0 => Some(*f as u32),
        Data::String(s) => s.trim().parse().ok(),
        _ => None,
    }
}

fn cell_to_date_string(cell: &Data) -> String {
    match cell {
        Data::String(s) => s.trim().to_string(),
        Data::DateTime(dt) => {
            if let Some(ndt) = dt.as_datetime() {
                ndt.format("%d/%m/%Y").to_string()
            } else {
                dt.to_string()
            }
        }
        Data::DateTimeIso(s) => s.trim().to_string(),
        Data::Int(i) => i.to_string(),
        Data::Float(f) => f.to_string(),
        _ => String::new(),
    }
}

fn parse_draw_rows(rows: &[Vec<Data>], ball_count: usize, max_ball: u8) -> Vec<DrawRecord> {
    let mut by_concurso: BTreeMap<u32, DrawRecord> = BTreeMap::new();

    for (row_idx, row) in rows.iter().enumerate() {
        if row_idx == 0 || row.len() < 2 + ball_count {
            continue;
        }
        let Some(concurso) = cell_to_u32(&row[0]) else {
            continue;
        };
        let data = cell_to_date_string(&row[1]);
        let mut bolas = Vec::with_capacity(ball_count);
        let mut valid = true;

        for cell in &row[2..2 + ball_count] {
            match cell_to_u32(cell).and_then(|v| u8::try_from(v).ok()) {
                Some(b) if b >= 1 && b <= max_ball => bolas.push(b),
                _ => {
                    valid = false;
                    break;
                }
            }
        }

        if !valid {
            continue;
        }
        bolas.sort_unstable();
        bolas.dedup();
        if bolas.len() != ball_count {
            continue;
        }

        by_concurso
            .entry(concurso)
            .or_insert(DrawRecord { concurso, data, bolas });
    }

    by_concurso.into_values().collect()
}

fn find_xlsx(dir: &Path, keywords: &[&str]) -> Result<PathBuf> {
    let entries = fs::read_dir(dir).with_context(|| format!("Falha ao ler diretório {:?}", dir))?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path
            .extension()
            .is_some_and(|e| e.to_string_lossy().eq_ignore_ascii_case("xlsx"))
        {
            if let Some(name) = path.file_name() {
                let lower = name.to_string_lossy().to_lowercase();
                if keywords.iter().any(|k| lower.contains(k)) {
                    return Ok(path);
                }
            }
        }
    }
    Err(anyhow!(
        "Nenhum arquivo XLSX correspondente a {:?} encontrado em {:?}",
        keywords,
        dir
    ))
}

fn read_xlsx_rows(path: &Path) -> Result<Vec<Vec<Data>>> {
    let mut workbook: Xlsx<_> =
        open_workbook(path).with_context(|| format!("Falha ao abrir XLSX {:?}", path))?;
    let sheet_name = workbook
        .sheet_names()
        .first()
        .cloned()
        .ok_or_else(|| anyhow!("XLSX sem planilhas: {:?}", path))?;
    let range = workbook
        .worksheet_range(&sheet_name)
        .with_context(|| format!("Falha ao ler planilha '{sheet_name}'"))?;
    Ok(range.rows().map(|r| r.to_vec()).collect())
}

fn export_modality(
    data_dir: &Path,
    out_path: &Path,
    keywords: &[&str],
    ball_count: usize,
    max_ball: u8,
) -> Result<usize> {
    let xlsx_path = find_xlsx(data_dir, keywords)?;
    let rows = read_xlsx_rows(&xlsx_path)?;
    let records = parse_draw_rows(&rows, ball_count, max_ball);
    if let Some(parent) = out_path.parent() {
        fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string(&records)?;
    fs::write(out_path, json)?;
    println!(
        "Exportados {} concursos de {:?} -> {:?}",
        records.len(),
        xlsx_path,
        out_path
    );
    Ok(records.len())
}

fn main() -> Result<()> {
    let data_dir = Path::new("data_dump");
    export_modality(
        data_dir,
        Path::new("public/data/mega-sena.json"),
        &["mega", "megasena", "mega_sena"],
        6,
        60,
    )?;
    export_modality(
        data_dir,
        Path::new("public/data/lotofacil.json"),
        &["loto", "lotofacil", "loto_facil"],
        15,
        25,
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_rows_sorts_balls_skips_invalid_and_deduplicates() {
        let rows = vec![
            vec![Data::String("Concurso".into()), Data::String("Data".into())],
            vec![
                Data::Int(2),
                Data::String("18/03/1996".into()),
                Data::Int(49),
                Data::Int(9),
                Data::Int(43),
                Data::Int(37),
                Data::Int(41),
                Data::Int(39),
            ],
            vec![
                Data::Int(2),
                Data::String("18/03/1996".into()),
                Data::Int(9),
                Data::Int(37),
                Data::Int(39),
                Data::Int(41),
                Data::Int(43),
                Data::Int(49),
            ],
            vec![
                Data::Int(1),
                Data::String("11/03/1996".into()),
                Data::Int(52),
                Data::Int(4),
                Data::Int(5),
                Data::Int(30),
                Data::Int(33),
                Data::Int(41),
            ],
            vec![
                Data::Int(3),
                Data::String("25/03/1996".into()),
                Data::Int(0),
                Data::Int(10),
                Data::Int(20),
                Data::Int(30),
                Data::Int(40),
                Data::Int(50),
            ],
        ];

        let parsed = parse_draw_rows(&rows, 6, 60);
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].concurso, 1);
        assert_eq!(parsed[0].bolas, vec![4, 5, 30, 33, 41, 52]);
        assert_eq!(parsed[1].concurso, 2);
        assert_eq!(parsed[1].bolas, vec![9, 37, 39, 41, 43, 49]);
    }
}
