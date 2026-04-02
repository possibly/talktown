use std::io::{self, BufRead};
use std::path::Path;
use talktown_core::name::{Ethnicity, Name};
use talktown_core::rng::SimRng;

/// Name corpus loaded from text files.
#[derive(Debug, Clone, Default)]
pub struct NameCorpus {
    pub masculine_names: Vec<String>,
    pub feminine_names: Vec<String>,
    pub english_surnames: Vec<String>,
    pub french_surnames: Vec<String>,
    pub german_surnames: Vec<String>,
    pub irish_surnames: Vec<String>,
    pub italian_surnames: Vec<String>,
    pub scandinavian_surnames: Vec<String>,
}

impl NameCorpus {
    /// Load from a directory containing the corpus text files.
    pub fn load_from_dir(dir: &Path) -> io::Result<Self> {
        Ok(Self {
            masculine_names: Self::load_file(&dir.join("masculine_names.txt"))?,
            feminine_names: Self::load_file(&dir.join("feminine_names.txt"))?,
            english_surnames: Self::load_file(&dir.join("english_surnames.txt"))?,
            french_surnames: Self::load_file(&dir.join("french_surnames.txt"))?,
            german_surnames: Self::load_file(&dir.join("german_surnames.txt"))?,
            irish_surnames: Self::load_file(&dir.join("irish_surnames.txt"))?,
            italian_surnames: Self::load_file(&dir.join("italian_surnames.txt"))?,
            scandinavian_surnames: Self::load_file(&dir.join("scandinavian_surnames.txt"))?,
        })
    }

    fn load_file(path: &Path) -> io::Result<Vec<String>> {
        if !path.exists() {
            return Ok(Vec::new());
        }
        let file = std::fs::File::open(path)?;
        let reader = io::BufReader::new(file);
        Ok(reader
            .lines()
            .filter_map(|l| l.ok())
            .filter(|l| !l.trim().is_empty())
            .map(|l| l.trim().to_string())
            .collect())
    }

    /// Generate a random masculine name.
    pub fn random_masculine_name(&self, rng: &mut SimRng) -> Option<Name> {
        rng.choose(&self.masculine_names)
            .map(|s| Name::new(s.clone()))
    }

    /// Generate a random feminine name.
    pub fn random_feminine_name(&self, rng: &mut SimRng) -> Option<Name> {
        rng.choose(&self.feminine_names)
            .map(|s| Name::new(s.clone()))
    }

    /// Generate a random surname with ethnicity.
    pub fn random_surname(&self, rng: &mut SimRng) -> Option<Name> {
        // Weight toward English surnames (most common in American towns)
        let roll = rng.random();
        let (names, ethnicity) = if roll < 0.5 {
            (&self.english_surnames, Ethnicity::English)
        } else if roll < 0.65 {
            (&self.german_surnames, Ethnicity::German)
        } else if roll < 0.8 {
            (&self.irish_surnames, Ethnicity::Irish)
        } else if roll < 0.88 {
            (&self.italian_surnames, Ethnicity::Italian)
        } else if roll < 0.94 {
            (&self.french_surnames, Ethnicity::French)
        } else {
            (&self.scandinavian_surnames, Ethnicity::Scandinavian)
        };

        rng.choose(names)
            .map(|s| Name::with_ethnicity(s.clone(), ethnicity))
    }

    /// Generate a surname from the same ethnicity as a given name.
    pub fn surname_matching_ethnicity(
        &self,
        rng: &mut SimRng,
        ethnicity: Ethnicity,
    ) -> Option<Name> {
        let names = match ethnicity {
            Ethnicity::English => &self.english_surnames,
            Ethnicity::French => &self.french_surnames,
            Ethnicity::German => &self.german_surnames,
            Ethnicity::Irish => &self.irish_surnames,
            Ethnicity::Italian => &self.italian_surnames,
            Ethnicity::Scandinavian => &self.scandinavian_surnames,
        };
        rng.choose(names)
            .map(|s| Name::with_ethnicity(s.clone(), ethnicity))
    }
}

/// Miscellaneous text corpora.
#[derive(Debug, Clone, Default)]
pub struct TextCorpus {
    pub settlement_names: Vec<String>,
    pub restaurant_names: Vec<String>,
    pub bar_names: Vec<String>,
    pub gravestone_headers: Vec<String>,
    pub gravestone_epitaphs: Vec<String>,
}

impl TextCorpus {
    pub fn load_from_dir(dir: &Path) -> io::Result<Self> {
        Ok(Self {
            settlement_names: NameCorpus::load_file(&dir.join("US_settlement_names.txt"))?,
            restaurant_names: NameCorpus::load_file(&dir.join("restaurant_names.txt"))?,
            bar_names: NameCorpus::load_file(&dir.join("bar_names.txt"))?,
            gravestone_headers: NameCorpus::load_file(&dir.join("gravestone_headers.txt"))?,
            gravestone_epitaphs: NameCorpus::load_file(&dir.join("gravestone_epitaphs.txt"))?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty_corpus() {
        let corpus = NameCorpus::default();
        assert!(corpus.masculine_names.is_empty());
        assert!(corpus.feminine_names.is_empty());
    }

    #[test]
    fn test_random_name_from_empty_corpus() {
        let corpus = NameCorpus::default();
        let mut rng = SimRng::new(42);
        assert!(corpus.random_masculine_name(&mut rng).is_none());
    }

    #[test]
    fn test_random_name_from_populated_corpus() {
        let corpus = NameCorpus {
            masculine_names: vec!["John".to_string(), "James".to_string(), "William".to_string()],
            ..Default::default()
        };
        let mut rng = SimRng::new(42);
        let name = corpus.random_masculine_name(&mut rng).unwrap();
        assert!(["John", "James", "William"].contains(&name.as_str()));
    }

    #[test]
    fn test_random_surname_has_ethnicity() {
        let corpus = NameCorpus {
            english_surnames: vec!["Smith".to_string()],
            german_surnames: vec!["Mueller".to_string()],
            irish_surnames: vec!["O'Brien".to_string()],
            italian_surnames: vec!["Rossi".to_string()],
            french_surnames: vec!["Dupont".to_string()],
            scandinavian_surnames: vec!["Johansson".to_string()],
            ..Default::default()
        };
        let mut rng = SimRng::new(42);
        let name = corpus.random_surname(&mut rng).unwrap();
        assert!(name.ethnicity.is_some());
    }

    #[test]
    fn test_surname_matching_ethnicity() {
        let corpus = NameCorpus {
            irish_surnames: vec!["O'Brien".to_string(), "Murphy".to_string()],
            ..Default::default()
        };
        let mut rng = SimRng::new(42);
        let name = corpus
            .surname_matching_ethnicity(&mut rng, Ethnicity::Irish)
            .unwrap();
        assert_eq!(name.ethnicity, Some(Ethnicity::Irish));
    }

    #[test]
    fn test_ethnicity_distribution() {
        use std::collections::HashMap;
        let corpus = NameCorpus {
            english_surnames: vec!["Smith".to_string()],
            german_surnames: vec!["Mueller".to_string()],
            irish_surnames: vec!["O'Brien".to_string()],
            italian_surnames: vec!["Rossi".to_string()],
            french_surnames: vec!["Dupont".to_string()],
            scandinavian_surnames: vec!["Johansson".to_string()],
            ..Default::default()
        };
        let mut counts: HashMap<Ethnicity, u32> = HashMap::new();
        for seed in 0..10000 {
            let mut rng = SimRng::new(seed);
            if let Some(name) = corpus.random_surname(&mut rng) {
                *counts.entry(name.ethnicity.unwrap()).or_default() += 1;
            }
        }
        // English should be most common (~50%)
        assert!(counts[&Ethnicity::English] > counts[&Ethnicity::Scandinavian]);
    }
}
