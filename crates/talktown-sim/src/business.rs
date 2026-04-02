use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use talktown_core::world::{BusinessType, OccupationType};

/// Data-driven business type definition.
/// Replaces the 50+ Python subclasses with configuration data.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BusinessTypeInfo {
    pub business_type: BusinessType,
    pub name_template: String,
    pub services: Vec<String>,
    pub required_workers: Vec<(OccupationType, u32)>,
    /// Year this business type first appears.
    pub advent_year: Option<i32>,
    /// Year this business type becomes anachronistic.
    pub demise_year: Option<i32>,
}

impl BusinessTypeInfo {
    /// Check if this business type is valid for the given year.
    pub fn is_valid_for_year(&self, year: i32) -> bool {
        if let Some(advent) = self.advent_year {
            if year < advent {
                return false;
            }
        }
        if let Some(demise) = self.demise_year {
            if year > demise {
                return false;
            }
        }
        true
    }
}

/// Build the default business type registry.
pub fn default_business_types() -> HashMap<BusinessType, BusinessTypeInfo> {
    let mut map = HashMap::new();

    map.insert(
        BusinessType::Farm,
        BusinessTypeInfo {
            business_type: BusinessType::Farm,
            name_template: "{owner} Farm".to_string(),
            services: vec!["food".to_string()],
            required_workers: vec![
                (OccupationType::Owner, 1),
                (OccupationType::Farmer, 2),
            ],
            advent_year: None,
            demise_year: None,
        },
    );

    map.insert(
        BusinessType::Bakery,
        BusinessTypeInfo {
            business_type: BusinessType::Bakery,
            name_template: "{owner}'s Bakery".to_string(),
            services: vec!["baked goods".to_string()],
            required_workers: vec![
                (OccupationType::Owner, 1),
                (OccupationType::Chef, 1),
                (OccupationType::Cashier, 1),
            ],
            advent_year: None,
            demise_year: None,
        },
    );

    map.insert(
        BusinessType::Hospital,
        BusinessTypeInfo {
            business_type: BusinessType::Hospital,
            name_template: "{city} Hospital".to_string(),
            services: vec!["medicine".to_string()],
            required_workers: vec![
                (OccupationType::Doctor, 2),
                (OccupationType::Nurse, 3),
                (OccupationType::Surgeon, 1),
                (OccupationType::Secretary, 1),
                (OccupationType::Janitor, 1),
            ],
            advent_year: None,
            demise_year: None,
        },
    );

    map.insert(
        BusinessType::Restaurant,
        BusinessTypeInfo {
            business_type: BusinessType::Restaurant,
            name_template: "{name}".to_string(),
            services: vec!["restaurant".to_string()],
            required_workers: vec![
                (OccupationType::Proprietor, 1),
                (OccupationType::Chef, 1),
                (OccupationType::Waiter, 2),
                (OccupationType::Cashier, 1),
            ],
            advent_year: None,
            demise_year: None,
        },
    );

    map.insert(
        BusinessType::School,
        BusinessTypeInfo {
            business_type: BusinessType::School,
            name_template: "{city} School".to_string(),
            services: vec!["education".to_string()],
            required_workers: vec![
                (OccupationType::Teacher, 3),
                (OccupationType::Janitor, 1),
                (OccupationType::Secretary, 1),
            ],
            advent_year: None,
            demise_year: None,
        },
    );

    map.insert(
        BusinessType::Barbershop,
        BusinessTypeInfo {
            business_type: BusinessType::Barbershop,
            name_template: "{owner}'s Barbershop".to_string(),
            services: vec!["haircut".to_string()],
            required_workers: vec![
                (OccupationType::Owner, 1),
                (OccupationType::Barber, 1),
            ],
            advent_year: None,
            demise_year: None,
        },
    );

    map.insert(
        BusinessType::CoalMine,
        BusinessTypeInfo {
            business_type: BusinessType::CoalMine,
            name_template: "{city} Coal Mine".to_string(),
            services: vec![],
            required_workers: vec![
                (OccupationType::Owner, 1),
                (OccupationType::Manager, 1),
            ],
            advent_year: None,
            demise_year: Some(1960),
        },
    );

    map.insert(
        BusinessType::Supermarket,
        BusinessTypeInfo {
            business_type: BusinessType::Supermarket,
            name_template: "{name} Supermarket".to_string(),
            services: vec![
                "food".to_string(),
                "meat".to_string(),
                "dairy".to_string(),
                "baked goods".to_string(),
            ],
            required_workers: vec![
                (OccupationType::Owner, 1),
                (OccupationType::Manager, 1),
                (OccupationType::Cashier, 3),
                (OccupationType::Janitor, 1),
            ],
            advent_year: Some(1945),
            demise_year: None,
        },
    );

    map
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_business_types_exist() {
        let types = default_business_types();
        assert!(types.contains_key(&BusinessType::Farm));
        assert!(types.contains_key(&BusinessType::Hospital));
        assert!(types.contains_key(&BusinessType::Restaurant));
    }

    #[test]
    fn test_farm_has_food_service() {
        let types = default_business_types();
        let farm = &types[&BusinessType::Farm];
        assert!(farm.services.contains(&"food".to_string()));
    }

    #[test]
    fn test_is_valid_for_year_no_constraints() {
        let types = default_business_types();
        let farm = &types[&BusinessType::Farm];
        assert!(farm.is_valid_for_year(1839));
        assert!(farm.is_valid_for_year(2000));
    }

    #[test]
    fn test_is_valid_for_year_with_demise() {
        let types = default_business_types();
        let coal_mine = &types[&BusinessType::CoalMine];
        assert!(coal_mine.is_valid_for_year(1900));
        assert!(!coal_mine.is_valid_for_year(1970));
    }

    #[test]
    fn test_is_valid_for_year_with_advent() {
        let types = default_business_types();
        let supermarket = &types[&BusinessType::Supermarket];
        assert!(!supermarket.is_valid_for_year(1940));
        assert!(supermarket.is_valid_for_year(1950));
    }

    #[test]
    fn test_required_workers() {
        let types = default_business_types();
        let hospital = &types[&BusinessType::Hospital];
        let total_workers: u32 = hospital.required_workers.iter().map(|(_, n)| n).sum();
        assert!(total_workers >= 5);
    }
}
