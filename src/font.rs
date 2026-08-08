//! Church Slavonic typefaces bundled with the game.
//!
//! The selectable families are the complete OTF collection published by the
//! Slavonic Computing Initiative. The unmodified files and their OFL-1.1
//! license live in `assets/fonts/church-slavonic`.

use serde::{Deserialize, Serialize};

/// A complete, standalone family from the SCI Church Slavonic font catalogue.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FontChoice {
    Acathist,
    Cathisma,
    Fedorovsk,
    /// Monospaced, broad-coverage face and therefore the game default.
    #[default]
    FiraSlav,
    Indiction,
    Menaion,
    Monomakh,
    Oglavie,
    Pochaevsk,
    Pomorsky,
    Ponomar,
    Shafarik,
    Triodion,
    Vertograd,
    Vilnius,
    Voskresensky,
}

impl FontChoice {
    pub const ALL: [Self; 16] = [
        Self::Acathist,
        Self::Cathisma,
        Self::Fedorovsk,
        Self::FiraSlav,
        Self::Indiction,
        Self::Menaion,
        Self::Monomakh,
        Self::Oglavie,
        Self::Pochaevsk,
        Self::Pomorsky,
        Self::Ponomar,
        Self::Shafarik,
        Self::Triodion,
        Self::Vertograd,
        Self::Vilnius,
        Self::Voskresensky,
    ];

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Acathist => "Acathist",
            Self::Cathisma => "Cathisma",
            Self::Fedorovsk => "Fedorovsk",
            Self::FiraSlav => "FiraSlav",
            Self::Indiction => "Indiction",
            Self::Menaion => "Menaion",
            Self::Monomakh => "Monomakh",
            Self::Oglavie => "Oglavie",
            Self::Pochaevsk => "Pochaevsk",
            Self::Pomorsky => "Pomorsky",
            Self::Ponomar => "Ponomar",
            Self::Shafarik => "Shafarik",
            Self::Triodion => "Triodion",
            Self::Vertograd => "Vertograd",
            Self::Vilnius => "Vilnius",
            Self::Voskresensky => "Voskresensky",
        }
    }

    pub fn from_name(value: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|choice| choice.display_name().eq_ignore_ascii_case(value.trim()))
    }

    pub fn next(self) -> Self {
        let index = Self::ALL
            .iter()
            .position(|candidate| *candidate == self)
            .unwrap_or_default();
        Self::ALL[(index + 1) % Self::ALL.len()]
    }

    pub fn previous(self) -> Self {
        let index = Self::ALL
            .iter()
            .position(|candidate| *candidate == self)
            .unwrap_or_default();
        Self::ALL[(index + Self::ALL.len() - 1) % Self::ALL.len()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalogue_navigation_wraps_without_skipping_a_family() {
        let mut current = FontChoice::default();
        let mut visited = std::collections::HashSet::new();
        for _ in 0..FontChoice::ALL.len() {
            assert!(visited.insert(current));
            current = current.next();
        }
        assert_eq!(current, FontChoice::default());
        assert_eq!(FontChoice::ALL[0].previous(), FontChoice::ALL[15]);
    }

    #[test]
    fn catalogue_names_round_trip_and_support_assets_are_present() {
        for choice in FontChoice::ALL {
            assert_eq!(FontChoice::from_name(choice.display_name()), Some(choice));
        }
        assert_eq!(
            FontChoice::from_name("firaslav"),
            Some(FontChoice::FiraSlav)
        );
        assert_eq!(FontChoice::from_name("unknown"), None);

        let fira_bold = include_bytes!("../assets/fonts/church-slavonic/FiraSlav-Bold.otf");
        let russian_mission =
            include_bytes!("../assets/fonts/experimental/RussianMission/RussianMission.otf");
        assert!(fira_bold.len() > 1_000);
        assert!(russian_mission.len() > 1_000);
        assert!(
            include_str!("../assets/fonts/church-slavonic/OFL.txt")
                .contains("SIL OPEN FONT LICENSE")
        );
        assert!(
            include_str!("../assets/fonts/experimental/RussianMission/README")
                .contains("PUBLIC DOMAIN")
        );
    }
}
