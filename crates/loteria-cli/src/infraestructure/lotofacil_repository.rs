use std::collections::HashSet;

use rusqlite::{params, Connection};
use uuid::Uuid;

use crate::domain::lotofacil::Lotofacil;

pub fn listar_historico_lotofacil(conn: &Connection) -> Result<Vec<Lotofacil>, rusqlite::Error> {
    let mut stmt = conn.prepare(
        "SELECT id, concurso, data,
                bola_1,  bola_2,  bola_3,  bola_4,  bola_5,
                bola_6,  bola_7,  bola_8,  bola_9,  bola_10,
                bola_11, bola_12, bola_13, bola_14, bola_15,
                inserted_at, COALESCE(generated_by_rust, 0)
         FROM t_lotofacil
         ORDER BY concurso ASC",
    )?;

    let rows = stmt.query_map([], |row| {
        let bolas: [Option<i64>; 15] = [
            row.get(3)?,  row.get(4)?,  row.get(5)?,  row.get(6)?,  row.get(7)?,
            row.get(8)?,  row.get(9)?,  row.get(10)?, row.get(11)?, row.get(12)?,
            row.get(13)?, row.get(14)?, row.get(15)?, row.get(16)?, row.get(17)?,
        ];

        let mut set = HashSet::new();
        for b in bolas {
            if let Some(v) = b { set.insert(v); }
        }

        Ok(Lotofacil {
            id:             row.get(0)?,
            concurso:       row.get(1)?,
            data:           row.get(2)?,
            bola_1:  bolas[0],  bola_2:  bolas[1],  bola_3:  bolas[2],
            bola_4:  bolas[3],  bola_5:  bolas[4],  bola_6:  bolas[5],
            bola_7:  bolas[6],  bola_8:  bolas[7],  bola_9:  bolas[8],
            bola_10: bolas[9],  bola_11: bolas[10], bola_12: bolas[11],
            bola_13: bolas[12], bola_14: bolas[13], bola_15: bolas[14],
            inserted_at:    row.get(18)?,
            generated_by_rust: row.get(19)?,
            set,
        })
    })?;

    Ok(rows.filter_map(|r| r.ok()).collect())
}

pub fn save_lotofacil(conn: &mut Connection, jogo: &Lotofacil) -> Result<(), anyhow::Error> {
    let tx = conn.transaction()?;
    let concurso = Uuid::new_v4().to_string();
    let data = chrono::Local::now().format("%d/%m/%Y").to_string();

    tx.execute(
        "INSERT INTO t_lotofacil
            (concurso, data,
             bola_1,  bola_2,  bola_3,  bola_4,  bola_5,
             bola_6,  bola_7,  bola_8,  bola_9,  bola_10,
             bola_11, bola_12, bola_13, bola_14, bola_15,
             generated_by_rust)
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18)",
        params![
            concurso, data,
            jogo.bola_1,  jogo.bola_2,  jogo.bola_3,  jogo.bola_4,  jogo.bola_5,
            jogo.bola_6,  jogo.bola_7,  jogo.bola_8,  jogo.bola_9,  jogo.bola_10,
            jogo.bola_11, jogo.bola_12, jogo.bola_13, jogo.bola_14, jogo.bola_15,
            jogo.generated_by_rust,
        ],
    )?;

    tx.commit()?;
    Ok(())
}

pub fn buscar_lotofacil_por_concurso(conn: &Connection, concurso: i64) -> Result<Option<Lotofacil>, rusqlite::Error> {
    let mut stmt = conn.prepare(
        "SELECT id, concurso, data,
                bola_1,  bola_2,  bola_3,  bola_4,  bola_5,
                bola_6,  bola_7,  bola_8,  bola_9,  bola_10,
                bola_11, bola_12, bola_13, bola_14, bola_15,
                inserted_at, COALESCE(generated_by_rust, 0)
         FROM t_lotofacil
         WHERE concurso = ?1",
    )?;

    let mut rows = stmt.query_map([concurso], |row| {
        let bolas: [Option<i64>; 15] = [
            row.get(3)?,  row.get(4)?,  row.get(5)?,  row.get(6)?,  row.get(7)?,
            row.get(8)?,  row.get(9)?,  row.get(10)?, row.get(11)?, row.get(12)?,
            row.get(13)?, row.get(14)?, row.get(15)?, row.get(16)?, row.get(17)?,
        ];

        let mut set = HashSet::new();
        for b in bolas {
            if let Some(v) = b { set.insert(v); }
        }

        Ok(Lotofacil {
            id:             row.get(0)?,
            concurso:       row.get(1)?,
            data:           row.get(2)?,
            bola_1:  bolas[0],  bola_2:  bolas[1],  bola_3:  bolas[2],
            bola_4:  bolas[3],  bola_5:  bolas[4],  bola_6:  bolas[5],
            bola_7:  bolas[6],  bola_8:  bolas[7],  bola_9:  bolas[8],
            bola_10: bolas[9],  bola_11: bolas[10], bola_12: bolas[11],
            bola_13: bolas[12], bola_14: bolas[13], bola_15: bolas[14],
            inserted_at:    row.get(18)?,
            generated_by_rust: row.get(19)?,
            set,
        })
    })?;

    if let Some(res) = rows.next() {
        res.map(Some)
    } else {
        Ok(None)
    }
}

