use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use talktown_core::date::SimDate;
use talktown_core::entity::{BusinessId, DwellingId, PersonId};

/// Where a person is located.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Location {
    Home(DwellingId),
    Business(BusinessId),
    VisitingDwelling(DwellingId),
    Cemetery,
    Nowhere,
}

/// Occasion for being at a location.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Occasion {
    Work,
    School,
    Home,
    Errand,
    Leisure,
    Visit,
}

/// Tracks a person's location history.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Whereabouts {
    pub person: PersonId,
    pub current_location: Location,
    pub current_occasion: Occasion,
    /// History: date -> (location, occasion)
    pub history: Vec<(SimDate, Location, Occasion)>,
}

impl Whereabouts {
    pub fn new(person: PersonId) -> Self {
        Self {
            person,
            current_location: Location::Nowhere,
            current_occasion: Occasion::Home,
            history: Vec::new(),
        }
    }

    /// Move to a new location.
    pub fn go_to(&mut self, location: Location, occasion: Occasion, date: SimDate) {
        self.history
            .push((date, self.current_location.clone(), self.current_occasion));
        self.current_location = location;
        self.current_occasion = occasion;
    }

    /// Get how many timesteps this person has been at their current location.
    pub fn time_at_current_location(&self) -> usize {
        let mut count = 1;
        for entry in self.history.iter().rev() {
            if entry.1 == self.current_location {
                count += 1;
            } else {
                break;
            }
        }
        count
    }
}

/// Track who is at each location during a timestep.
#[derive(Debug, Default)]
pub struct LocationTracker {
    pub people_at: HashMap<Location, Vec<PersonId>>,
}

impl LocationTracker {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, person: PersonId, location: Location) {
        self.people_at
            .entry(location)
            .or_default()
            .push(person);
    }

    pub fn people_at_location(&self, location: &Location) -> &[PersonId] {
        self.people_at
            .get(location)
            .map(|v| v.as_slice())
            .unwrap_or(&[])
    }

    pub fn clear(&mut self) {
        self.people_at.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use slotmap::SlotMap;
    use talktown_core::date::SimDate;

    fn make_ids() -> (PersonId, DwellingId, BusinessId) {
        let mut persons: SlotMap<PersonId, ()> = SlotMap::with_key();
        let mut dwellings: SlotMap<DwellingId, ()> = SlotMap::with_key();
        let mut businesses: SlotMap<BusinessId, ()> = SlotMap::with_key();
        (
            persons.insert(()),
            dwellings.insert(()),
            businesses.insert(()),
        )
    }

    #[test]
    fn test_whereabouts_creation() {
        let (person, _, _) = make_ids();
        let w = Whereabouts::new(person);
        assert_eq!(w.current_location, Location::Nowhere);
        assert!(w.history.is_empty());
    }

    #[test]
    fn test_go_to() {
        let (person, dwelling, _) = make_ids();
        let mut w = Whereabouts::new(person);
        w.go_to(
            Location::Home(dwelling),
            Occasion::Home,
            SimDate::new(1979, 8, 19),
        );
        assert_eq!(w.current_location, Location::Home(dwelling));
        assert_eq!(w.history.len(), 1);
    }

    #[test]
    fn test_go_to_preserves_history() {
        let (person, dwelling, business) = make_ids();
        let mut w = Whereabouts::new(person);
        w.go_to(
            Location::Home(dwelling),
            Occasion::Home,
            SimDate::new(1979, 8, 19),
        );
        w.go_to(
            Location::Business(business),
            Occasion::Work,
            SimDate::new(1979, 8, 19),
        );
        assert_eq!(w.history.len(), 2);
        assert_eq!(w.current_location, Location::Business(business));
    }

    #[test]
    fn test_location_tracker() {
        let (p1, dwelling, business) = make_ids();
        let mut persons: SlotMap<PersonId, ()> = SlotMap::with_key();
        let p2 = persons.insert(());

        let mut tracker = LocationTracker::new();
        let home = Location::Home(dwelling);
        let work = Location::Business(business);

        tracker.register(p1, home.clone());
        tracker.register(p2, home.clone());

        assert_eq!(tracker.people_at_location(&home).len(), 2);
        assert_eq!(tracker.people_at_location(&work).len(), 0);
    }

    #[test]
    fn test_location_tracker_clear() {
        let (person, dwelling, _) = make_ids();
        let mut tracker = LocationTracker::new();
        tracker.register(person, Location::Home(dwelling));
        tracker.clear();
        assert!(tracker.people_at.is_empty());
    }
}
