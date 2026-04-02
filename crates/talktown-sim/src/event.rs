use talktown_core::date::SimDate;
use talktown_core::entity::*;
use talktown_core::world::*;

/// Create a birth event and set up the new person in the world.
pub fn process_birth(
    world: &mut talktown_core::world::World,
    person: PersonId,
    mother: Option<PersonId>,
    father: Option<PersonId>,
    doctor: Option<PersonId>,
) -> EventId {
    world.record_event(EventKind::Birth {
        person,
        mother,
        father,
        doctor,
    })
}

/// Process a death event.
pub fn process_death(
    world: &mut talktown_core::world::World,
    person: PersonId,
    next_of_kin: Option<PersonId>,
) -> EventId {
    if let Some(p) = world.persons.get_mut(person) {
        p.alive = false;
        p.death_date = Some(world.date);
    }
    world.record_event(EventKind::Death {
        person,
        next_of_kin,
    })
}

/// Process a hiring event.
pub fn process_hiring(
    world: &mut talktown_core::world::World,
    person: PersonId,
    business: BusinessId,
    occupation: OccupationType,
) -> EventId {
    if let Some(biz) = world.businesses.get_mut(business) {
        if !biz.employees.contains(&person) {
            biz.employees.push(person);
        }
    }
    world.record_event(EventKind::Hiring {
        person,
        business,
        occupation,
    })
}

/// Process a firing event.
pub fn process_firing(
    world: &mut talktown_core::world::World,
    person: PersonId,
    business: BusinessId,
) -> EventId {
    if let Some(biz) = world.businesses.get_mut(business) {
        biz.employees.retain(|&e| e != person);
        biz.former_employees.push(person);
    }
    world.record_event(EventKind::Firing { person, business })
}

/// Process a marriage event.
pub fn process_marriage(
    world: &mut talktown_core::world::World,
    spouse_a: PersonId,
    spouse_b: PersonId,
) -> EventId {
    world.record_event(EventKind::Marriage { spouse_a, spouse_b })
}

/// Process a move-in event.
pub fn process_move_in(
    world: &mut talktown_core::world::World,
    person: PersonId,
    dwelling: DwellingId,
) -> EventId {
    if let Some(d) = world.dwellings.get_mut(dwelling) {
        if !d.residents.contains(&person) {
            d.residents.push(person);
        }
    }
    if let Some(p) = world.persons.get_mut(person) {
        p.home = Some(dwelling);
    }
    world.record_event(EventKind::MoveIn { person, dwelling })
}

/// Process a move-out event.
pub fn process_move_out(
    world: &mut talktown_core::world::World,
    person: PersonId,
    dwelling: DwellingId,
) -> EventId {
    if let Some(d) = world.dwellings.get_mut(dwelling) {
        d.residents.retain(|&r| r != person);
    }
    world.record_event(EventKind::MoveOut { person, dwelling })
}

/// Calculate a person's current age given the simulation date.
pub fn calculate_age(birth_date: &SimDate, current_date: &SimDate) -> u32 {
    let mut age = (current_date.year - birth_date.year) as u32;
    if current_date.month < birth_date.month
        || (current_date.month == birth_date.month && current_date.day < birth_date.day)
    {
        age = age.saturating_sub(1);
    }
    age
}

#[cfg(test)]
mod tests {
    use super::*;
    use talktown_core::config::Config;
    use talktown_core::date::SimDate;
    use talktown_core::name::Name;

    fn test_world() -> World {
        World::new(Config::default(), 42)
    }

    fn spawn_test_person(world: &mut World, name: &str) -> PersonId {
        world.spawn_person(PersonCore {
            first_name: Name::new(name),
            middle_name: None,
            last_name: Name::new("Test"),
            suffix: None,
            sex: Sex::Male,
            birth_date: world.date,
            death_date: None,
            alive: true,
            home: None,
            money: 0,
        })
    }

    #[test]
    fn test_process_birth_creates_event() {
        let mut world = test_world();
        let person = spawn_test_person(&mut world, "Baby");
        let eid = process_birth(&mut world, person, None, None, None);
        assert!(matches!(world.events[eid].kind, EventKind::Birth { .. }));
    }

    #[test]
    fn test_process_death_marks_person_dead() {
        let mut world = test_world();
        let person = spawn_test_person(&mut world, "Elder");
        assert!(world.persons[person].alive);
        process_death(&mut world, person, None);
        assert!(!world.persons[person].alive);
        assert!(world.persons[person].death_date.is_some());
    }

    #[test]
    fn test_process_hiring_adds_employee() {
        let mut world = test_world();
        let person = spawn_test_person(&mut world, "Worker");
        let biz = world.spawn_business(BusinessCore {
            business_type: BusinessType::Farm,
            name: "Test Farm".to_string(),
            lot: None,
            owner: None,
            founder: None,
            founded: world.date,
            closed: None,
            employees: vec![],
            former_employees: vec![],
        });
        process_hiring(&mut world, person, biz, OccupationType::Farmer);
        assert!(world.businesses[biz].employees.contains(&person));
    }

    #[test]
    fn test_process_firing_removes_employee() {
        let mut world = test_world();
        let person = spawn_test_person(&mut world, "Worker");
        let biz = world.spawn_business(BusinessCore {
            business_type: BusinessType::Farm,
            name: "Test Farm".to_string(),
            lot: None,
            owner: None,
            founder: None,
            founded: world.date,
            closed: None,
            employees: vec![person],
            former_employees: vec![],
        });
        process_firing(&mut world, person, biz);
        assert!(!world.businesses[biz].employees.contains(&person));
        assert!(world.businesses[biz].former_employees.contains(&person));
    }

    #[test]
    fn test_process_marriage_creates_event() {
        let mut world = test_world();
        let a = spawn_test_person(&mut world, "Alice");
        let b = spawn_test_person(&mut world, "Bob");
        let eid = process_marriage(&mut world, a, b);
        assert!(matches!(
            world.events[eid].kind,
            EventKind::Marriage { .. }
        ));
    }

    #[test]
    fn test_move_in_and_out() {
        let mut world = test_world();
        let person = spawn_test_person(&mut world, "Mover");
        let dwelling = world.spawn_dwelling(Dwelling {
            dwelling_type: DwellingType::House,
            lot: None,
            address: None,
            residents: vec![],
            owners: vec![],
        });

        process_move_in(&mut world, person, dwelling);
        assert!(world.dwellings[dwelling].residents.contains(&person));
        assert_eq!(world.persons[person].home, Some(dwelling));

        process_move_out(&mut world, person, dwelling);
        assert!(!world.dwellings[dwelling].residents.contains(&person));
    }

    #[test]
    fn test_calculate_age_same_year() {
        let birth = SimDate::new(1950, 6, 15);
        let now = SimDate::new(1950, 12, 1);
        assert_eq!(calculate_age(&birth, &now), 0);
    }

    #[test]
    fn test_calculate_age_birthday_passed() {
        let birth = SimDate::new(1950, 6, 15);
        let now = SimDate::new(1979, 8, 19);
        assert_eq!(calculate_age(&birth, &now), 29);
    }

    #[test]
    fn test_calculate_age_birthday_not_yet() {
        let birth = SimDate::new(1950, 10, 15);
        let now = SimDate::new(1979, 8, 19);
        assert_eq!(calculate_age(&birth, &now), 28);
    }

    #[test]
    fn test_event_ordering_preserved() {
        let mut world = test_world();
        let p1 = spawn_test_person(&mut world, "A");
        let p2 = spawn_test_person(&mut world, "B");
        let e1 = process_birth(&mut world, p1, None, None, None);
        let e2 = process_birth(&mut world, p2, None, None, None);
        assert!(world.events[e1].event_number < world.events[e2].event_number);
    }
}
