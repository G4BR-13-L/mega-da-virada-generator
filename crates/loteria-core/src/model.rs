use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Modalidade {
    MegaSena,
    Lotofacil,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DrawRecord {
    pub concurso: u32,
    pub data: String,
    pub bolas: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MegaSena {
    pub concurso: u32,
    pub data: String,
    pub bolas: [u8; 6],
    pub bitmask: u64,
}

impl MegaSena {
    pub fn from_sorted(concurso: u32, data: String, mut bolas: [u8; 6]) -> Result<Self, String> {
        bolas.sort_unstable();
        let mut mask = 0u64;
        for &n in &bolas {
            if !(1..=60).contains(&n) {
                return Err(format!("Número fora do intervalo da Mega-Sena (1-60): {n}"));
            }
            let bit = 1u64 << (n - 1);
            if mask & bit != 0 {
                return Err(format!("Número duplicado na Mega-Sena: {n}"));
            }
            mask |= bit;
        }
        Ok(Self {
            concurso,
            data,
            bolas,
            bitmask: mask,
        })
    }

    pub fn from_slice(nums: &[u8]) -> Result<Self, String> {
        if nums.len() != 6 {
            return Err(format!(
                "Mega-Sena exige exatamente 6 números, recebido {}",
                nums.len()
            ));
        }
        let mut arr = [0u8; 6];
        arr.copy_from_slice(nums);
        Self::from_sorted(0, String::new(), arr)
    }

    pub fn from_draw_record(rec: &DrawRecord) -> Result<Self, String> {
        if rec.bolas.len() != 6 {
            return Err(format!(
                "Concurso {} inválido: esperado 6 bolas, encontrado {}",
                rec.concurso,
                rec.bolas.len()
            ));
        }
        let mut arr = [0u8; 6];
        arr.copy_from_slice(&rec.bolas);
        Self::from_sorted(rec.concurso, rec.data.clone(), arr)
    }

    pub fn soma(&self) -> u16 {
        self.bolas.iter().map(|&n| n as u16).sum()
    }

    pub fn pares(&self) -> u8 {
        self.bolas.iter().filter(|&&n| n % 2 == 0).count() as u8
    }

    pub fn bitmask(&self) -> u64 {
        self.bitmask
    }

    pub fn intersecao(&self, other: &Self) -> u8 {
        (self.bitmask & other.bitmask).count_ones() as u8
    }

    pub fn to_draw_record(&self) -> DrawRecord {
        DrawRecord {
            concurso: self.concurso,
            data: self.data.clone(),
            bolas: self.bolas.to_vec(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lotofacil {
    pub concurso: u32,
    pub data: String,
    pub bolas: [u8; 15],
    pub bitmask: u32,
}

impl Lotofacil {
    pub fn from_sorted(concurso: u32, data: String, mut bolas: [u8; 15]) -> Result<Self, String> {
        bolas.sort_unstable();
        let mut mask = 0u32;
        for &n in &bolas {
            if !(1..=25).contains(&n) {
                return Err(format!("Número fora do intervalo da Lotofácil (1-25): {n}"));
            }
            let bit = 1u32 << (n - 1);
            if mask & bit != 0 {
                return Err(format!("Número duplicado na Lotofácil: {n}"));
            }
            mask |= bit;
        }
        Ok(Self {
            concurso,
            data,
            bolas,
            bitmask: mask,
        })
    }

    pub fn from_slice(nums: &[u8]) -> Result<Self, String> {
        if nums.len() != 15 {
            return Err(format!(
                "Lotofácil exige exatamente 15 números, recebido {}",
                nums.len()
            ));
        }
        let mut arr = [0u8; 15];
        arr.copy_from_slice(nums);
        Self::from_sorted(0, String::new(), arr)
    }

    pub fn from_draw_record(rec: &DrawRecord) -> Result<Self, String> {
        if rec.bolas.len() != 15 {
            return Err(format!(
                "Concurso {} inválido: esperado 15 bolas, encontrado {}",
                rec.concurso,
                rec.bolas.len()
            ));
        }
        let mut arr = [0u8; 15];
        arr.copy_from_slice(&rec.bolas);
        Self::from_sorted(rec.concurso, rec.data.clone(), arr)
    }

    pub fn soma(&self) -> u16 {
        self.bolas.iter().map(|&n| n as u16).sum()
    }

    pub fn pares(&self) -> u8 {
        self.bolas.iter().filter(|&&n| n % 2 == 0).count() as u8
    }

    pub fn bitmask(&self) -> u32 {
        self.bitmask
    }

    pub fn intersecao(&self, other: &Self) -> u8 {
        (self.bitmask & other.bitmask).count_ones() as u8
    }

    pub fn to_draw_record(&self) -> DrawRecord {
        DrawRecord {
            concurso: self.concurso,
            data: self.data.clone(),
            bolas: self.bolas.to_vec(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mega_sena_bitmask_and_intersecao() {
        let a = MegaSena::from_slice(&[1, 10, 20, 30, 40, 60]).unwrap();
        let b = MegaSena::from_slice(&[1, 10, 25, 35, 45, 60]).unwrap();
        assert_eq!(a.intersecao(&b), 3);
        assert_eq!(a.soma(), 161);
        assert_eq!(a.pares(), 5);
    }

    #[test]
    fn mega_sena_rejects_duplicates_and_out_of_range() {
        assert!(MegaSena::from_slice(&[5, 5, 10, 20, 30, 40]).is_err());
        assert!(MegaSena::from_slice(&[0, 10, 20, 30, 40, 50]).is_err());
        assert!(MegaSena::from_slice(&[1, 10, 20, 30, 40, 61]).is_err());
        assert!(MegaSena::from_slice(&[1, 10, 20, 30, 40]).is_err());
    }

    #[test]
    fn lotofacil_validates_and_computes_bitmask() {
        let a = Lotofacil::from_slice(&[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]).unwrap();
        let b = Lotofacil::from_slice(&[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 25]).unwrap();
        assert_eq!(a.intersecao(&b), 14);
        assert_eq!(a.soma(), 120);
        assert_eq!(a.pares(), 7);
        assert!(Lotofacil::from_slice(&[1, 1, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]).is_err());
        assert!(Lotofacil::from_slice(&[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 26]).is_err());
    }
}
