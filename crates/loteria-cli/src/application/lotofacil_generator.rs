use std::collections::HashSet;

use rand::seq::IteratorRandom;

use crate::domain::lotofacil::Lotofacil;

pub struct RandomLotofacilGenerator;

impl RandomLotofacilGenerator {
    /// Sorteia 15 números únicos de 1 a 25 (regras da Lotofácil)
    pub fn generate(&self) -> Lotofacil {
        let mut rng = rand::rng();
        let mut numbers: Vec<i64> = (1i64..=25)
            .choose_multiple(&mut rng, 15)
            .into_iter()
            .collect();
        numbers.sort_unstable();

        let set: HashSet<i64> = numbers.iter().cloned().collect();

        Lotofacil {
            id: 0,
            concurso: 999999,
            data: chrono::Local::now().format("%d/%m/%Y").to_string(),
            bola_1:  Some(numbers[0]),
            bola_2:  Some(numbers[1]),
            bola_3:  Some(numbers[2]),
            bola_4:  Some(numbers[3]),
            bola_5:  Some(numbers[4]),
            bola_6:  Some(numbers[5]),
            bola_7:  Some(numbers[6]),
            bola_8:  Some(numbers[7]),
            bola_9:  Some(numbers[8]),
            bola_10: Some(numbers[9]),
            bola_11: Some(numbers[10]),
            bola_12: Some(numbers[11]),
            bola_13: Some(numbers[12]),
            bola_14: Some(numbers[13]),
            bola_15: Some(numbers[14]),
            inserted_at: String::from("gerado"),
            generated_by_rust: true,
            set,
        }
    }
}
