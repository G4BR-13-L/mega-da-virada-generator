use serde::{Deserialize, Serialize};

use crate::model::{DrawRecord, Lotofacil, MegaSena};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SearchFilter {
    pub concurso: Option<u32>,
    pub data: Option<String>,
    #[serde(default)]
    pub dezenas: Vec<u8>,
    #[serde(default = "default_page")]
    pub page: usize,
    #[serde(default = "default_page_size")]
    pub page_size: usize,
}

fn default_page() -> usize {
    1
}

fn default_page_size() -> usize {
    20
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub total: usize,
    pub page: usize,
    pub page_size: usize,
    pub items: Vec<DrawRecord>,
}

pub fn search_mega_sena(historico: &[MegaSena], filter: &SearchFilter) -> SearchResult {
    let page = filter.page.max(1);
    let page_size = filter.page_size.clamp(1, 100);
    let data_query = filter
        .data
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_lowercase);

    let mut query_mask = 0u64;
    for &n in &filter.dezenas {
        if (1..=60).contains(&n) {
            query_mask |= 1u64 << (n - 1);
        }
    }

    let matched: Vec<&MegaSena> = historico
        .iter()
        .rev()
        .filter(|d| {
            if let Some(c) = filter.concurso {
                if d.concurso != c {
                    return false;
                }
            }
            if let Some(ref dq) = data_query {
                if !d.data.to_lowercase().contains(dq) {
                    return false;
                }
            }
            if query_mask != 0 && (d.bitmask & query_mask) != query_mask {
                return false;
            }
            true
        })
        .collect();

    let total = matched.len();
    let start = (page - 1).saturating_mul(page_size).min(total);
    let end = start.saturating_add(page_size).min(total);
    let items = matched[start..end]
        .iter()
        .map(|d| d.to_draw_record())
        .collect();

    SearchResult {
        total,
        page,
        page_size,
        items,
    }
}

pub fn search_lotofacil(historico: &[Lotofacil], filter: &SearchFilter) -> SearchResult {
    let page = filter.page.max(1);
    let page_size = filter.page_size.clamp(1, 100);
    let data_query = filter
        .data
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_lowercase);

    let mut query_mask = 0u32;
    for &n in &filter.dezenas {
        if (1..=25).contains(&n) {
            query_mask |= 1u32 << (n - 1);
        }
    }

    let matched: Vec<&Lotofacil> = historico
        .iter()
        .rev()
        .filter(|d| {
            if let Some(c) = filter.concurso {
                if d.concurso != c {
                    return false;
                }
            }
            if let Some(ref dq) = data_query {
                if !d.data.to_lowercase().contains(dq) {
                    return false;
                }
            }
            if query_mask != 0 && (d.bitmask & query_mask) != query_mask {
                return false;
            }
            true
        })
        .collect();

    let total = matched.len();
    let start = (page - 1).saturating_mul(page_size).min(total);
    let end = start.saturating_add(page_size).min(total);
    let items = matched[start..end]
        .iter()
        .map(|d| d.to_draw_record())
        .collect();

    SearchResult {
        total,
        page,
        page_size,
        items,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn searches_by_concurso_date_and_numbers_descending_with_pagination() {
        let hist = vec![
            MegaSena::from_sorted(1, "11/03/1996".into(), [4, 5, 30, 33, 41, 52]).unwrap(),
            MegaSena::from_sorted(2, "18/03/1996".into(), [9, 37, 39, 41, 43, 49]).unwrap(),
            MegaSena::from_sorted(3, "25/03/1996".into(), [10, 11, 29, 30, 36, 47]).unwrap(),
        ];

        let all = search_mega_sena(
            &hist,
            &SearchFilter {
                page: 1,
                page_size: 2,
                ..Default::default()
            },
        );
        assert_eq!(all.total, 3);
        assert_eq!(all.items.len(), 2);
        assert_eq!(all.items[0].concurso, 3);
        assert_eq!(all.items[1].concurso, 2);

        let by_num = search_mega_sena(
            &hist,
            &SearchFilter {
                dezenas: vec![30],
                page: 1,
                page_size: 10,
                ..Default::default()
            },
        );
        assert_eq!(by_num.total, 2);
        assert_eq!(by_num.items[0].concurso, 3);
        assert_eq!(by_num.items[1].concurso, 1);

        let by_c = search_mega_sena(
            &hist,
            &SearchFilter {
                concurso: Some(2),
                page: 1,
                page_size: 10,
                ..Default::default()
            },
        );
        assert_eq!(by_c.total, 1);
        assert_eq!(by_c.items[0].concurso, 2);

        let by_d = search_mega_sena(
            &hist,
            &SearchFilter {
                data: Some("18/03".into()),
                page: 1,
                page_size: 10,
                ..Default::default()
            },
        );
        assert_eq!(by_d.total, 1);
        assert_eq!(by_d.items[0].concurso, 2);
    }
}
