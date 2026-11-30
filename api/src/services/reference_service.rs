use crate::constants::SUPPORTED_CROPS;
use crate::models::dtos::{CropDto, Page, ValidListCropsQuery};

/// Read-only reference data used by client forms (no database access).
#[derive(Clone, Default)]
pub struct ReferenceService;

impl ReferenceService {
    pub fn new() -> Self {
        Self
    }

    pub fn list_crops(&self, query: &ValidListCropsQuery) -> Page<CropDto> {
        let needle = query.search.as_deref().map(str::to_lowercase);

        let matching: Vec<CropDto> = SUPPORTED_CROPS
            .iter()
            .enumerate()
            .filter(|(_, name)| {
                needle
                    .as_deref()
                    .is_none_or(|n| name.to_lowercase().contains(n))
            })
            .map(|(i, name)| CropDto {
                model_label: i as i32 + 1,
                name,
            })
            .collect();

        let total = matching.len() as i64;
        let items = matching
            .into_iter()
            .skip(query.offset as usize)
            .take(query.limit as usize)
            .collect();

        Page {
            items,
            total,
            limit: query.limit,
            offset: query.offset,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn query(search: Option<&str>, limit: i64, offset: i64) -> ValidListCropsQuery {
        ValidListCropsQuery {
            search: search.map(String::from),
            limit,
            offset,
        }
    }

    #[test]
    fn labels_follow_model_order() {
        let page = ReferenceService::new().list_crops(&query(None, 100, 0));
        assert_eq!(page.total, 22);
        assert_eq!(page.items[0].model_label, 1);
        assert_eq!(page.items[0].name, "Rice");
        assert_eq!(page.items[21].name, "Coffee");
    }

    #[test]
    fn search_is_case_insensitive() {
        let page = ReferenceService::new().list_crops(&query(Some("BEAN"), 100, 0));
        let names: Vec<_> = page.items.iter().map(|c| c.name).collect();
        assert_eq!(names, vec!["Mungbean", "Mothbeans", "Kidneybeans"]);
        assert_eq!(page.total, 3);
    }

    #[test]
    fn pagination_slices_but_reports_full_total() {
        let page = ReferenceService::new().list_crops(&query(None, 5, 20));
        assert_eq!(page.total, 22);
        assert_eq!(page.items.len(), 2);
        assert_eq!(page.items[0].name, "Chickpea");
    }
}
