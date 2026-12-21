use std::collections::HashSet;

use rand::seq::IteratorRandom;

use crate::domain::mega_sena::MegaSena;

pub trait MegaSenaGenerator {
    fn generate(&self) -> MegaSena;
}

pub struct RandomMegaSenaGenerator;

impl MegaSenaGenerator for RandomMegaSenaGenerator {
    fn generate(&self) -> MegaSena {
        let mut rng = rand::rng();
        let mut numbers: Vec<i64> = (1i64..=60)
            .choose_multiple(&mut rng, 6)
            .into_iter()
            .collect();
        numbers.sort_unstable();

        let set: HashSet<i64> = numbers.iter().cloned().collect();

        MegaSena {
            id: 0,
            concurso: 999999,
            data: String::from("31/12/2025"),
            bola_1: Some(numbers[0]),
            bola_2: Some(numbers[1]),
            bola_3: Some(numbers[2]),
            bola_4: Some(numbers[3]),
            bola_5: Some(numbers[4]),
            bola_6: Some(numbers[5]),
            inserted_at: String::from("gerado"),
            generated_by_rust: true,
            set,
        }
    }
}
