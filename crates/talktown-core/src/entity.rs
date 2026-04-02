use serde::{Deserialize, Serialize};
use slotmap::new_key_type;

// Typed entity IDs using slotmap's key system.
// Each entity type gets its own key type for type safety.

new_key_type! {
    pub struct PersonId;
    pub struct BusinessId;
    pub struct LotId;
    pub struct DwellingId;
    pub struct EventId;
    pub struct BlockId;
    pub struct StreetId;
}

/// A unique sequential ID for ordering events within the same timestep.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct EventNumber(pub u64);

impl EventNumber {
    pub fn advance(&mut self) -> EventNumber {
        let current = *self;
        self.0 += 1;
        current
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use slotmap::SlotMap;

    #[test]
    fn test_person_id_is_unique() {
        let mut map: SlotMap<PersonId, &str> = SlotMap::with_key();
        let id1 = map.insert("Alice");
        let id2 = map.insert("Bob");
        assert_ne!(id1, id2);
        assert_eq!(map[id1], "Alice");
        assert_eq!(map[id2], "Bob");
    }

    #[test]
    fn test_business_id_separate_from_person_id() {
        // Different key types can't be mixed - this is a compile-time guarantee.
        // We test that both can be created independently.
        let mut persons: SlotMap<PersonId, &str> = SlotMap::with_key();
        let mut businesses: SlotMap<BusinessId, &str> = SlotMap::with_key();
        let pid = persons.insert("Alice");
        let bid = businesses.insert("Farm");
        // Both exist in their respective maps
        assert_eq!(persons[pid], "Alice");
        assert_eq!(businesses[bid], "Farm");
    }

    #[test]
    fn test_event_number_sequential() {
        let mut counter = EventNumber(0);
        assert_eq!(counter.advance(), EventNumber(0));
        assert_eq!(counter.advance(), EventNumber(1));
        assert_eq!(counter.advance(), EventNumber(2));
    }

    #[test]
    fn test_event_number_ordering() {
        let a = EventNumber(5);
        let b = EventNumber(10);
        assert!(a < b);
    }

    #[test]
    fn test_slot_removal_and_reuse() {
        let mut map: SlotMap<PersonId, &str> = SlotMap::with_key();
        let id1 = map.insert("Alice");
        map.remove(id1);
        assert!(!map.contains_key(id1));
        let id2 = map.insert("Bob");
        // Slot may be reused but key is different (generation incremented)
        assert_ne!(id1, id2);
    }
}
