use slotmap::SlotMap;

use crate::config::Config;
use crate::date::{SimDate, TimeOfDay};
use crate::entity::*;
use crate::name::Name;
use crate::rng::SimRng;

/// Sex of a person.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Sex {
    Male,
    Female,
}

/// Core identity of a person (the "entity" row).
/// All other person data lives in component maps keyed by PersonId.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PersonCore {
    pub first_name: Name,
    pub middle_name: Option<Name>,
    pub last_name: Name,
    pub suffix: Option<String>,
    pub sex: Sex,
    pub birth_date: SimDate,
    pub death_date: Option<SimDate>,
    pub alive: bool,
    pub home: Option<DwellingId>,
    pub money: i32,
}

/// The types of businesses, replacing the Python class hierarchy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum BusinessType {
    ApartmentComplex,
    Bank,
    Bar,
    Barbershop,
    Bakery,
    BlacksmithShop,
    Brewery,
    BusDepot,
    Butchershop,
    CandyStore,
    CarpentryCompany,
    Cemetery,
    CityHall,
    ClothingStore,
    CoalMine,
    Dairy,
    Deli,
    DentistOffice,
    DepartmentStore,
    Distillery,
    DrugStore,
    Farm,
    FireStation,
    Foundry,
    FurnitureStore,
    GeneralStore,
    GroceryStore,
    Hospital,
    Hotel,
    Inn,
    InsuranceCompany,
    JeweleryShop,
    LawFirm,
    OptometryClinic,
    PaintingCompany,
    Pharmacy,
    PlasticsCompany,
    PlumbingCompany,
    PoliceStation,
    Quarry,
    RealtyFirm,
    Restaurant,
    School,
    ShoemakerShop,
    Supermarket,
    TailorShop,
    TattooShop,
    Tavern,
    TaxiCompany,
    University,
}

/// The types of occupations, replacing the Python class hierarchy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum OccupationType {
    Architect,
    Barber,
    Barkeeper,
    BusDriver,
    Cashier,
    Chef,
    Concierge,
    DayShiftManager,
    Doctor,
    Dentist,
    Farmer,
    Firefighter,
    Groundskeeper,
    Janitor,
    Lawyer,
    Manager,
    Mortician,
    Nurse,
    NightShiftManager,
    Optometrist,
    Owner,
    Pharmacist,
    PlasticSurgeon,
    PoliceOfficer,
    Professor,
    Proprietor,
    Secretary,
    Surgeon,
    TattooArtist,
    Teacher,
    Waiter,
    Whitaker,
}

/// Record of a person's occupation.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct OccupationRecord {
    pub occupation_type: OccupationType,
    pub business: BusinessId,
    pub shift: TimeOfDay,
    pub start_date: SimDate,
    pub end_date: Option<SimDate>,
    pub hiring_event: Option<EventId>,
}

/// Core identity of a business.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BusinessCore {
    pub business_type: BusinessType,
    pub name: String,
    pub lot: Option<LotId>,
    pub owner: Option<PersonId>,
    pub founder: Option<PersonId>,
    pub founded: SimDate,
    pub closed: Option<SimDate>,
    pub employees: Vec<PersonId>,
    pub former_employees: Vec<PersonId>,
}

/// A spatial lot in the city grid.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Lot {
    pub x: f64,
    pub y: f64,
    pub street: Option<StreetId>,
    pub block: Option<BlockId>,
    pub address: Option<u32>,
    pub building: Option<BuildingRef>,
}

/// What's built on a lot.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum BuildingRef {
    Business(BusinessId),
    Dwelling(DwellingId),
}

/// A dwelling place (house or apartment).
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Dwelling {
    pub dwelling_type: DwellingType,
    pub lot: Option<LotId>,
    pub address: Option<String>,
    pub residents: Vec<PersonId>,
    pub owners: Vec<PersonId>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum DwellingType {
    House,
    Apartment,
}

/// An event that occurred in the simulation.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Event {
    pub kind: EventKind,
    pub date: SimDate,
    pub event_number: EventNumber,
}

/// All event types as an enum, replacing the Python Event subclass hierarchy.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum EventKind {
    Birth {
        person: PersonId,
        mother: Option<PersonId>,
        father: Option<PersonId>,
        doctor: Option<PersonId>,
    },
    Death {
        person: PersonId,
        next_of_kin: Option<PersonId>,
    },
    Marriage {
        spouse_a: PersonId,
        spouse_b: PersonId,
    },
    Divorce {
        spouse_a: PersonId,
        spouse_b: PersonId,
    },
    Hiring {
        person: PersonId,
        business: BusinessId,
        occupation: OccupationType,
    },
    Firing {
        person: PersonId,
        business: BusinessId,
    },
    Resignation {
        person: PersonId,
        business: BusinessId,
    },
    Retirement {
        person: PersonId,
        business: BusinessId,
    },
    HomeConstruction {
        dwelling: DwellingId,
        architect: Option<PersonId>,
    },
    HomePurchase {
        dwelling: DwellingId,
        buyer: PersonId,
        seller: Option<PersonId>,
    },
    MoveIn {
        person: PersonId,
        dwelling: DwellingId,
    },
    MoveOut {
        person: PersonId,
        dwelling: DwellingId,
    },
    BusinessConstruction {
        business: BusinessId,
    },
    BusinessClosure {
        business: BusinessId,
    },
    Adoption {
        adoptee: PersonId,
        parent: PersonId,
    },
    NameChange {
        person: PersonId,
        old_name: Name,
        new_name: Name,
    },
}

/// A street in the city.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Street {
    pub name: String,
    pub number: Option<u32>,
}

/// A city block.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Block {
    pub number: u32,
    pub street: StreetId,
    pub lots: Vec<LotId>,
}

/// The ECS World: central container for all simulation state.
pub struct World {
    // Entity storage
    pub persons: SlotMap<PersonId, PersonCore>,
    pub businesses: SlotMap<BusinessId, BusinessCore>,
    pub lots: SlotMap<LotId, Lot>,
    pub dwellings: SlotMap<DwellingId, Dwelling>,
    pub events: SlotMap<EventId, Event>,
    pub streets: SlotMap<StreetId, Street>,
    pub blocks: SlotMap<BlockId, Block>,

    // Singletons
    pub config: Config,
    pub rng: SimRng,
    pub date: SimDate,
    pub event_counter: EventNumber,
    pub city_name: Option<String>,
}

impl World {
    pub fn new(config: Config, seed: u64) -> Self {
        let date = SimDate::new(
            config.world.date_worldgen_begins.0,
            config.world.date_worldgen_begins.1,
            config.world.date_worldgen_begins.2,
        );
        Self {
            persons: SlotMap::with_key(),
            businesses: SlotMap::with_key(),
            lots: SlotMap::with_key(),
            dwellings: SlotMap::with_key(),
            events: SlotMap::with_key(),
            streets: SlotMap::with_key(),
            blocks: SlotMap::with_key(),
            config,
            rng: SimRng::new(seed),
            date,
            event_counter: EventNumber(0),
            city_name: None,
        }
    }

    /// Spawn a new person entity and return their ID.
    pub fn spawn_person(&mut self, core: PersonCore) -> PersonId {
        self.persons.insert(core)
    }

    /// Spawn a new business entity and return its ID.
    pub fn spawn_business(&mut self, core: BusinessCore) -> BusinessId {
        self.businesses.insert(core)
    }

    /// Spawn a new lot and return its ID.
    pub fn spawn_lot(&mut self, lot: Lot) -> LotId {
        self.lots.insert(lot)
    }

    /// Spawn a new dwelling and return its ID.
    pub fn spawn_dwelling(&mut self, dwelling: Dwelling) -> DwellingId {
        self.dwellings.insert(dwelling)
    }

    /// Record an event and return its ID.
    pub fn record_event(&mut self, kind: EventKind) -> EventId {
        let event = Event {
            kind,
            date: self.date,
            event_number: self.event_counter.advance(),
        };
        self.events.insert(event)
    }

    /// Advance the simulation clock by one timestep.
    pub fn advance_time(&mut self) {
        self.date.advance();
    }

    /// Get the gameplay-begins date as a SimDate.
    pub fn gameplay_begins_date(&self) -> SimDate {
        SimDate::new(
            self.config.world.date_gameplay_begins.0,
            self.config.world.date_gameplay_begins.1,
            self.config.world.date_gameplay_begins.2,
        )
    }

    /// Check if worldgen is complete (current date >= gameplay begins date).
    pub fn worldgen_complete(&self) -> bool {
        self.date >= self.gameplay_begins_date()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_world() -> World {
        World::new(Config::default(), 42)
    }

    #[test]
    fn test_world_creation() {
        let world = test_world();
        assert_eq!(world.date.year, 1839);
        assert_eq!(world.date.month, 8);
        assert_eq!(world.date.day, 20);
        assert_eq!(world.persons.len(), 0);
        assert_eq!(world.businesses.len(), 0);
    }

    #[test]
    fn test_spawn_person() {
        let mut world = test_world();
        let person = PersonCore {
            first_name: Name::new("Alice"),
            middle_name: None,
            last_name: Name::new("Smith"),
            suffix: None,
            sex: Sex::Female,
            birth_date: SimDate::new(1839, 8, 20),
            death_date: None,
            alive: true,
            home: None,
            money: 0,
        };
        let id = world.spawn_person(person);
        assert_eq!(world.persons.len(), 1);
        assert_eq!(world.persons[id].first_name.value, "Alice");
    }

    #[test]
    fn test_spawn_multiple_persons() {
        let mut world = test_world();
        let id1 = world.spawn_person(PersonCore {
            first_name: Name::new("Alice"),
            middle_name: None,
            last_name: Name::new("Smith"),
            suffix: None,
            sex: Sex::Female,
            birth_date: SimDate::new(1839, 1, 1),
            death_date: None,
            alive: true,
            home: None,
            money: 0,
        });
        let id2 = world.spawn_person(PersonCore {
            first_name: Name::new("Bob"),
            middle_name: None,
            last_name: Name::new("Jones"),
            suffix: None,
            sex: Sex::Male,
            birth_date: SimDate::new(1840, 5, 15),
            death_date: None,
            alive: true,
            home: None,
            money: 100,
        });
        assert_ne!(id1, id2);
        assert_eq!(world.persons.len(), 2);
    }

    #[test]
    fn test_spawn_business() {
        let mut world = test_world();
        let biz = BusinessCore {
            business_type: BusinessType::Farm,
            name: "Smith Farm".to_string(),
            lot: None,
            owner: None,
            founder: None,
            founded: world.date,
            closed: None,
            employees: vec![],
            former_employees: vec![],
        };
        let id = world.spawn_business(biz);
        assert_eq!(world.businesses[id].business_type, BusinessType::Farm);
    }

    #[test]
    fn test_record_event() {
        let mut world = test_world();
        let person = world.spawn_person(PersonCore {
            first_name: Name::new("Baby"),
            middle_name: None,
            last_name: Name::new("Smith"),
            suffix: None,
            sex: Sex::Female,
            birth_date: world.date,
            death_date: None,
            alive: true,
            home: None,
            money: 0,
        });
        let eid = world.record_event(EventKind::Birth {
            person,
            mother: None,
            father: None,
            doctor: None,
        });
        assert_eq!(world.events.len(), 1);
        assert_eq!(world.events[eid].event_number, EventNumber(0));
        assert_eq!(world.events[eid].date, world.date);
    }

    #[test]
    fn test_event_numbering_sequential() {
        let mut world = test_world();
        let p1 = world.spawn_person(PersonCore {
            first_name: Name::new("A"),
            middle_name: None,
            last_name: Name::new("A"),
            suffix: None,
            sex: Sex::Female,
            birth_date: world.date,
            death_date: None,
            alive: true,
            home: None,
            money: 0,
        });
        let p2 = world.spawn_person(PersonCore {
            first_name: Name::new("B"),
            middle_name: None,
            last_name: Name::new("B"),
            suffix: None,
            sex: Sex::Male,
            birth_date: world.date,
            death_date: None,
            alive: true,
            home: None,
            money: 0,
        });
        let e1 = world.record_event(EventKind::Birth {
            person: p1,
            mother: None,
            father: None,
            doctor: None,
        });
        let e2 = world.record_event(EventKind::Birth {
            person: p2,
            mother: None,
            father: None,
            doctor: None,
        });
        assert!(world.events[e1].event_number < world.events[e2].event_number);
    }

    #[test]
    fn test_advance_time() {
        let mut world = test_world();
        let original_date = world.date;
        world.advance_time(); // day -> night
        assert_ne!(world.date, original_date);
        assert_eq!(world.date.time_of_day, crate::date::TimeOfDay::Night);
    }

    #[test]
    fn test_worldgen_not_complete_at_start() {
        let world = test_world();
        assert!(!world.worldgen_complete());
    }

    #[test]
    fn test_gameplay_begins_date() {
        let world = test_world();
        let gbd = world.gameplay_begins_date();
        assert_eq!(gbd.year, 1979);
        assert_eq!(gbd.month, 8);
        assert_eq!(gbd.day, 19);
    }

    #[test]
    fn test_spawn_lot() {
        let mut world = test_world();
        let lot = Lot {
            x: 1.0,
            y: 2.0,
            street: None,
            block: None,
            address: None,
            building: None,
        };
        let id = world.spawn_lot(lot);
        assert_eq!(world.lots[id].x, 1.0);
    }

    #[test]
    fn test_spawn_dwelling() {
        let mut world = test_world();
        let dwelling = Dwelling {
            dwelling_type: DwellingType::House,
            lot: None,
            address: None,
            residents: vec![],
            owners: vec![],
        };
        let id = world.spawn_dwelling(dwelling);
        assert_eq!(world.dwellings[id].dwelling_type, DwellingType::House);
    }

    #[test]
    fn test_deterministic_rng_in_world() {
        let mut w1 = World::new(Config::default(), 42);
        let mut w2 = World::new(Config::default(), 42);
        let v1 = w1.rng.random();
        let v2 = w2.rng.random();
        assert_eq!(v1, v2);
    }
}
