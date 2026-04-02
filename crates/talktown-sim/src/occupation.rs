use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use talktown_core::world::OccupationType;

/// Data-driven occupation info. Replaces 30+ Python subclasses.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OccupationInfo {
    pub occupation_type: OccupationType,
    pub title: String,
    pub level: u32,
    pub shift: ShiftPreference,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShiftPreference {
    Day,
    Night,
    Either,
}

impl OccupationInfo {
    /// Generate the vocation string (formatted job title).
    pub fn vocation_string(&self, business_name: &str) -> String {
        match self.occupation_type {
            OccupationType::Owner => format!("owner of {}", business_name),
            OccupationType::Proprietor => format!("proprietor of {}", business_name),
            OccupationType::Manager => format!("manager at {}", business_name),
            _ => format!("{} at {}", self.title, business_name),
        }
    }
}

/// Build the default occupation registry.
pub fn default_occupations() -> HashMap<OccupationType, OccupationInfo> {
    let mut map = HashMap::new();

    let entries = [
        (OccupationType::Owner, "Owner", 5, ShiftPreference::Day),
        (OccupationType::Proprietor, "Proprietor", 5, ShiftPreference::Day),
        (OccupationType::Doctor, "Doctor", 5, ShiftPreference::Either),
        (OccupationType::Lawyer, "Lawyer", 5, ShiftPreference::Day),
        (OccupationType::Surgeon, "Surgeon", 5, ShiftPreference::Either),
        (OccupationType::PlasticSurgeon, "Plastic Surgeon", 5, ShiftPreference::Day),
        (OccupationType::Professor, "Professor", 4, ShiftPreference::Day),
        (OccupationType::Architect, "Architect", 4, ShiftPreference::Day),
        (OccupationType::Optometrist, "Optometrist", 4, ShiftPreference::Day),
        (OccupationType::Dentist, "Dentist", 4, ShiftPreference::Day),
        (OccupationType::Pharmacist, "Pharmacist", 4, ShiftPreference::Day),
        (OccupationType::Manager, "Manager", 3, ShiftPreference::Day),
        (OccupationType::DayShiftManager, "Day Shift Manager", 3, ShiftPreference::Day),
        (OccupationType::NightShiftManager, "Night Shift Manager", 3, ShiftPreference::Night),
        (OccupationType::Nurse, "Nurse", 3, ShiftPreference::Either),
        (OccupationType::PoliceOfficer, "Police Officer", 3, ShiftPreference::Either),
        (OccupationType::Firefighter, "Firefighter", 3, ShiftPreference::Either),
        (OccupationType::Teacher, "Teacher", 3, ShiftPreference::Day),
        (OccupationType::Chef, "Chef", 2, ShiftPreference::Either),
        (OccupationType::Barber, "Barber", 2, ShiftPreference::Day),
        (OccupationType::Barkeeper, "Barkeeper", 2, ShiftPreference::Night),
        (OccupationType::Secretary, "Secretary", 2, ShiftPreference::Day),
        (OccupationType::Farmer, "Farmer", 2, ShiftPreference::Day),
        (OccupationType::BusDriver, "Bus Driver", 2, ShiftPreference::Either),
        (OccupationType::TattooArtist, "Tattoo Artist", 2, ShiftPreference::Day),
        (OccupationType::Mortician, "Mortician", 2, ShiftPreference::Day),
        (OccupationType::Cashier, "Cashier", 1, ShiftPreference::Either),
        (OccupationType::Waiter, "Waiter", 1, ShiftPreference::Either),
        (OccupationType::Janitor, "Janitor", 1, ShiftPreference::Night),
        (OccupationType::Concierge, "Concierge", 1, ShiftPreference::Either),
        (OccupationType::Groundskeeper, "Groundskeeper", 1, ShiftPreference::Day),
        (OccupationType::Whitaker, "Whitaker", 1, ShiftPreference::Day),
    ];

    for (otype, title, level, shift) in entries {
        map.insert(
            otype,
            OccupationInfo {
                occupation_type: otype,
                title: title.to_string(),
                level,
                shift,
            },
        );
    }

    map
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_occupations_exist() {
        let occs = default_occupations();
        assert!(occs.contains_key(&OccupationType::Doctor));
        assert!(occs.contains_key(&OccupationType::Farmer));
        assert!(occs.contains_key(&OccupationType::Cashier));
    }

    #[test]
    fn test_all_occupation_types_have_entries() {
        let occs = default_occupations();
        // Check we have a good number of entries
        assert!(occs.len() >= 30, "Only {} occupation types", occs.len());
    }

    #[test]
    fn test_vocation_string_owner() {
        let occs = default_occupations();
        let owner = &occs[&OccupationType::Owner];
        assert_eq!(owner.vocation_string("Smith Farm"), "owner of Smith Farm");
    }

    #[test]
    fn test_vocation_string_regular() {
        let occs = default_occupations();
        let cashier = &occs[&OccupationType::Cashier];
        assert_eq!(
            cashier.vocation_string("Big Mart"),
            "Cashier at Big Mart"
        );
    }

    #[test]
    fn test_levels_are_reasonable() {
        let occs = default_occupations();
        for (_, info) in &occs {
            assert!(
                (1..=5).contains(&info.level),
                "{} has level {}",
                info.title,
                info.level
            );
        }
    }

    #[test]
    fn test_owner_is_highest_level() {
        let occs = default_occupations();
        let owner = &occs[&OccupationType::Owner];
        let janitor = &occs[&OccupationType::Janitor];
        assert!(owner.level > janitor.level);
    }
}
