//! Sports: sport names, invented teams and stadiums, athlete names,
//! positions, Olympic sports, and martial arts.
//!
//! Locale handling: `sport()` returns Indonesian sport names for
//! `id_ID` (e.g. `"Sepak Bola"`) and English names otherwise. The
//! remaining methods always return English generic terms; team and
//! stadium names are invented in every locale.
//!
//! Provenance: every list in this file is a curated set of common
//! generic sporting terms written for unifake, not copied from
//! incumbent faker libraries' lists. Team names combine an invented
//! place name with a generic mascot, and stadium names are composed
//! from generic words, so no real team, league, or venue is named.

use crate::locale::Locale;
use crate::rng::DeterministicRng;
use crate::util::pick;
use alloc::format;
use alloc::string::String;

/// Sport names (English).
const SPORTS: &[&str] = &[
    "Soccer",
    "Basketball",
    "Baseball",
    "American Football",
    "Ice Hockey",
    "Tennis",
    "Golf",
    "Volleyball",
    "Rugby",
    "Cricket",
    "Badminton",
    "Table Tennis",
    "Swimming",
    "Athletics",
    "Cycling",
    "Boxing",
    "Wrestling",
    "Judo",
    "Karate",
    "Taekwondo",
    "Fencing",
    "Archery",
    "Shooting",
    "Rowing",
    "Canoeing",
    "Kayaking",
    "Sailing",
    "Surfing",
    "Skateboarding",
    "Sport Climbing",
    "Skiing",
    "Snowboarding",
    "Figure Skating",
    "Speed Skating",
    "Curling",
    "Bobsleigh",
    "Weightlifting",
    "Gymnastics",
    "Triathlon",
    "Marathon Running",
    "Handball",
    "Water Polo",
    "Field Hockey",
    "Lacrosse",
    "Softball",
    "Beach Volleyball",
    "Squash",
    "Racquetball",
    "Bowling",
    "Darts",
    "Billiards",
    "Chess",
    "Esports",
    "Motorsport",
    "Horse Racing",
    "Equestrian",
    "Pentathlon",
    "Decathlon",
    "Heptathlon",
    "Synchronized Swimming",
];

/// Sport names in Indonesian, for `id_ID`.
const ID_SPORTS: &[&str] = &[
    "Sepak Bola",
    "Bola Basket",
    "Bola Voli",
    "Bulu Tangkis",
    "Tenis Meja",
    "Tenis Lapangan",
    "Renang",
    "Atletik",
    "Balap Sepeda",
    "Tinju",
    "Gulat",
    "Judo",
    "Karate",
    "Taekwondo",
    "Pencak Silat",
    "Anggar",
    "Panahan",
    "Menembak",
    "Dayung",
    "Layar",
    "Selancar",
    "Panjat Tebing",
    "Angkat Besi",
    "Senam",
    "Triatlon",
    "Maraton",
    "Futsal",
    "Sepak Takraw",
    "Bola Tangan",
    "Polo Air",
    "Hoki Lapangan",
    "Kriket",
    "Bisbol",
    "Sofbol",
    "Golf",
    "Boling",
    "Catur",
    "Balap Motor",
    "Balap Mobil",
    "Pacuan Kuda",
    "Berkuda",
    "Lompat Jauh",
    "Lompat Tinggi",
    "Lari Sprint",
    "Lempar Lembing",
    "Tolak Peluru",
    "Loncat Indah",
    "Selam",
    "Arung Jeram",
    "Panjat Pinang",
];

/// Olympic sport names (English; summer and winter).
const OLYMPIC_SPORTS: &[&str] = &[
    "Athletics",
    "Swimming",
    "Artistic Gymnastics",
    "Rhythmic Gymnastics",
    "Trampoline",
    "Basketball",
    "Football",
    "Volleyball",
    "Beach Volleyball",
    "Handball",
    "Hockey",
    "Rugby Sevens",
    "Tennis",
    "Table Tennis",
    "Badminton",
    "Boxing",
    "Judo",
    "Wrestling",
    "Taekwondo",
    "Fencing",
    "Archery",
    "Shooting",
    "Weightlifting",
    "Cycling Road",
    "Cycling Track",
    "Mountain Biking",
    "BMX Racing",
    "Equestrian Dressage",
    "Equestrian Jumping",
    "Modern Pentathlon",
    "Rowing",
    "Canoe Slalom",
    "Canoe Sprint",
    "Sailing",
    "Triathlon",
    "Marathon Swimming",
    "Artistic Swimming",
    "Diving",
    "Water Polo",
    "Sport Climbing",
    "Skateboarding",
    "Surfing",
    "Breaking",
    "Alpine Skiing",
    "Cross-country Skiing",
    "Ski Jumping",
    "Snowboarding",
    "Figure Skating",
    "Speed Skating",
    "Ice Hockey",
];

/// Martial art names (generic).
const MARTIAL_ARTS: &[&str] = &[
    "Karate",
    "Judo",
    "Taekwondo",
    "Kung Fu",
    "Aikido",
    "Jujutsu",
    "Brazilian Jiu-jitsu",
    "Muay Thai",
    "Kickboxing",
    "Boxing",
    "Wrestling",
    "Sumo",
    "Kendo",
    "Iaido",
    "Hapkido",
    "Tang Soo Do",
    "Wing Chun",
    "Tai Chi",
    "Baguazhang",
    "Xingyiquan",
    "Shaolin Kung Fu",
    "Wushu",
    "Krav Maga",
    "Capoeira",
    "Pencak Silat",
    "Silat",
    "Arnis",
    "Eskrima",
    "Kali",
    "Sambo",
    "Savate",
    "Lethwei",
    "Bokator",
    "Kalaripayattu",
    "Gatka",
    "Malla-yuddha",
    "Ssireum",
    "Shuai Jiao",
    "Sanda",
    "Jeet Kune Do",
];

/// Invented place names for team names (city-like, not real cities).
const TEAM_PLACES: &[&str] = &[
    "Aldergrove",
    "Briarfield",
    "Cedarport",
    "Dunhaven",
    "Elmsworth",
    "Fairhollow",
    "Granite Hollow",
    "Harborview",
    "Ironbridge",
    "Juniper City",
    "Kingsmere",
    "Lakewood",
    "Maplecrest",
    "Northfield",
    "Oakridge",
    "Pinehurst",
    "Quartz City",
    "Riverton",
    "Stonebridge",
    "Thornbury",
    "Union Vale",
    "Valleyford",
    "Westbrook",
    "Yorkmere",
    "Zephyr City",
    "Amberfield",
    "Bayshore",
    "Cliffside",
    "Driftwood",
    "Eastvale",
    "Fox Hollow",
    "Goldfield",
    "Highland Moor",
    "Ivory Bay",
    "Jasper Vale",
    "Kestrel Bay",
    "Lakeside",
    "Milltown",
    "Newhaven",
    "Oceanview",
    "Port Aurora",
    "Quarry Town",
    "Redwood Vale",
    "Silvermere",
    "Timberline",
    "Umber Falls",
    "Vale City",
    "Willow Creek",
    "Xenith Falls",
    "Yarrow City",
];

/// Team mascot names (generic).
const MASCOTS: &[&str] = &[
    "Eagles",
    "Falcons",
    "Hawks",
    "Wolves",
    "Bears",
    "Lions",
    "Tigers",
    "Panthers",
    "Sharks",
    "Dolphins",
    "Mustangs",
    "Stallions",
    "Bulls",
    "Bison",
    "Rams",
    "Vikings",
    "Knights",
    "Warriors",
    "Titans",
    "Giants",
    "Comets",
    "Meteors",
    "Stars",
    "Rockets",
    "Thunder",
    "Lightning",
    "Storm",
    "Hurricanes",
    "Cyclones",
    "Avalanche",
    "Pirates",
    "Raiders",
    "Bandits",
    "Outlaws",
    "Rangers",
    "Scouts",
    "Pioneers",
    "Explorers",
    "Voyagers",
    "Nomads",
    "Dragons",
    "Phoenix",
    "Griffins",
    "Wizards",
    "Royals",
    "Monarchs",
    "Kings",
    "Queens",
    "Sentinels",
    "Guardians",
];

/// Athlete first names (curated common given names).
const ATHLETE_FIRST_NAMES: &[&str] = &[
    "Alex", "Jordan", "Taylor", "Morgan", "Casey", "Jamie", "Riley", "Avery", "Quinn", "Skyler",
    "Cameron", "Dakota", "Emerson", "Finley", "Harper", "Hayden", "Jesse", "Kai", "Logan", "Micah",
    "Noah", "Parker", "Reese", "Rowan", "Sage", "Sam", "Sidney", "Tatum", "Wren", "Zion", "Andre",
    "Bianca", "Carlos", "Diana", "Elena", "Felix", "Greta", "Hassan", "Ingrid", "Jonas", "Kira",
    "Lars", "Marta", "Nils", "Olga", "Pavel", "Rosa", "Stefan", "Tania", "Victor",
];

/// Athlete last names (curated common surnames).
const ATHLETE_LAST_NAMES: &[&str] = &[
    "Anderson", "Brown", "Clark", "Davis", "Evans", "Garcia", "Harris", "Johnson", "Kim", "Lee",
    "Martinez", "Nguyen", "O'Brien", "Patel", "Robinson", "Smith", "Taylor", "Thomas", "Walker",
    "Williams", "Wilson", "Wright", "Young", "Adams", "Baker", "Carter", "Diaz", "Edwards",
    "Fischer", "Gomez", "Hoffman", "Ivanov", "Jensen", "Kovac", "Larsen", "Moreau", "Novak",
    "Okafor", "Petrov", "Rossi", "Silva", "Tanaka", "Ueda", "Vargas", "Weber", "Xu", "Yamada",
    "Zhang", "Ali", "Berg",
];

/// Playing positions across common team sports (generic).
const POSITIONS: &[&str] = &[
    "Goalkeeper",
    "Defender",
    "Center Back",
    "Full Back",
    "Wing Back",
    "Midfielder",
    "Defensive Midfielder",
    "Attacking Midfielder",
    "Winger",
    "Striker",
    "Forward",
    "Center Forward",
    "Point Guard",
    "Shooting Guard",
    "Small Forward",
    "Power Forward",
    "Center",
    "Pitcher",
    "Catcher",
    "First Baseman",
    "Second Baseman",
    "Shortstop",
    "Third Baseman",
    "Left Fielder",
    "Center Fielder",
    "Right Fielder",
    "Quarterback",
    "Running Back",
    "Wide Receiver",
    "Tight End",
    "Linebacker",
    "Cornerback",
    "Safety",
    "Kicker",
    "Punter",
    "Goaltender",
    "Defenseman",
    "Left Wing",
    "Right Wing",
    "Setter",
    "Libero",
    "Outside Hitter",
    "Middle Blocker",
    "Opposite Hitter",
    "Prop",
    "Hooker",
    "Lock",
    "Flanker",
    "Scrum-half",
    "Fly-half",
];

/// Stadium name openers (generic words and invented names).
const STADIUM_OPENERS: &[&str] = &[
    "Grand",
    "National",
    "Olympic",
    "Memorial",
    "Victory",
    "Liberty",
    "Unity",
    "Harmony",
    "Sunrise",
    "Sunset",
    "Riverside",
    "Lakeside",
    "Hillside",
    "Meadowbrook",
    "Stonebridge",
    "Ironworks",
    "Harbor",
    "Summit",
    "Crown",
    "Starlight",
    "Aldergrove",
    "Briarfield",
    "Cedarport",
    "Dunhaven",
    "Elmsworth",
    "Fairhollow",
    "Granite",
    "Juniper",
    "Kingsmere",
    "Maplecrest",
    "Northgate",
    "Oakridge",
    "Pinehurst",
    "Riverton",
    "Thornbury",
    "Westbrook",
    "Amberfield",
    "Bayshore",
    "Cliffside",
    "Eastvale",
];

/// Stadium name suffixes (generic).
const STADIUM_SUFFIXES: &[&str] = &[
    "Stadium", "Arena", "Dome", "Field", "Park", "Grounds", "Coliseum", "Bowl", "Center", "Complex",
];

/// Sports generator. Obtain via the `Faker` accessor for this module.
#[derive(Debug)]
#[allow(clippy::module_name_repetitions)]
pub struct Sports<'a> {
    rng: &'a mut DeterministicRng,
    locale: Locale,
}

impl<'a> Sports<'a> {
    pub(crate) fn new(rng: &'a mut DeterministicRng, locale: Locale) -> Self {
        Self { rng, locale }
    }

    /// A sport name, e.g. `"Basketball"` or, for `id_ID`,
    /// `"Sepak Bola"`.
    #[must_use]
    pub fn sport(&mut self) -> &'static str {
        match self.locale.code() {
            "id_ID" => pick(self.rng, ID_SPORTS),
            _ => pick(self.rng, SPORTS),
        }
    }

    /// An invented team name: invented place plus generic mascot,
    /// e.g. `"Riverton Eagles"`. Never a real team.
    #[must_use]
    pub fn team_name(&mut self) -> String {
        let place = pick(self.rng, TEAM_PLACES);
        let mascot = pick(self.rng, MASCOTS);
        format!("{place} {mascot}")
    }

    /// An athlete first name, e.g. `"Jordan"`.
    #[must_use]
    pub fn athlete_first_name(&mut self) -> &'static str {
        pick(self.rng, ATHLETE_FIRST_NAMES)
    }

    /// An athlete last name, e.g. `"Anderson"`.
    #[must_use]
    pub fn athlete_last_name(&mut self) -> &'static str {
        pick(self.rng, ATHLETE_LAST_NAMES)
    }

    /// A full athlete name, e.g. `"Jordan Anderson"`.
    #[must_use]
    pub fn athlete_name(&mut self) -> String {
        let first = self.athlete_first_name();
        let last = self.athlete_last_name();
        format!("{first} {last}")
    }

    /// A playing position from a common team sport, e.g.
    /// `"Goalkeeper"` or `"Point Guard"`.
    #[must_use]
    pub fn position(&mut self) -> &'static str {
        pick(self.rng, POSITIONS)
    }

    /// An Olympic sport name, e.g. `"Artistic Gymnastics"`.
    #[must_use]
    pub fn olympic_sport(&mut self) -> &'static str {
        pick(self.rng, OLYMPIC_SPORTS)
    }

    /// A martial art name, e.g. `"Brazilian Jiu-jitsu"`.
    #[must_use]
    pub fn martial_art(&mut self) -> &'static str {
        pick(self.rng, MARTIAL_ARTS)
    }

    /// An invented stadium name from generic words, e.g.
    /// `"Riverside Stadium"`. Never a real venue.
    #[must_use]
    pub fn stadium_name(&mut self) -> String {
        let opener = pick(self.rng, STADIUM_OPENERS);
        let suffix = pick(self.rng, STADIUM_SUFFIXES);
        format!("{opener} {suffix}")
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Sports, ATHLETE_FIRST_NAMES, ATHLETE_LAST_NAMES, MARTIAL_ARTS, MASCOTS, OLYMPIC_SPORTS,
        POSITIONS, SPORTS, STADIUM_OPENERS, STADIUM_SUFFIXES, TEAM_PLACES,
    };
    use crate::locale::Locale;
    use crate::rng::DeterministicRng;

    #[cfg(feature = "locale-en-us")]
    #[test]
    fn picks_come_from_their_lists() {
        let mut rng = DeterministicRng::from_seed(42);
        let mut sports = Sports::new(&mut rng, Locale::default());
        for _ in 0..300 {
            assert!(SPORTS.contains(&sports.sport()));
            assert!(ATHLETE_FIRST_NAMES.contains(&sports.athlete_first_name()));
            assert!(ATHLETE_LAST_NAMES.contains(&sports.athlete_last_name()));
            assert!(POSITIONS.contains(&sports.position()));
            assert!(OLYMPIC_SPORTS.contains(&sports.olympic_sport()));
            assert!(MARTIAL_ARTS.contains(&sports.martial_art()));
        }
    }

    #[test]
    fn composed_names_are_well_formed() {
        let mut rng = DeterministicRng::from_seed(7);
        let mut sports = Sports::new(&mut rng, Locale::default());
        for _ in 0..300 {
            let team = sports.team_name();
            assert!(
                TEAM_PLACES.iter().any(|place| team.starts_with(place)),
                "bad team place: {team}"
            );
            assert!(
                MASCOTS.iter().any(|mascot| team.ends_with(mascot)),
                "bad team mascot: {team}"
            );
            let athlete = sports.athlete_name();
            assert!(
                ATHLETE_FIRST_NAMES
                    .iter()
                    .any(|first| athlete.starts_with(first)),
                "bad athlete first name: {athlete}"
            );
            assert!(
                ATHLETE_LAST_NAMES
                    .iter()
                    .any(|last| athlete.ends_with(last)),
                "bad athlete last name: {athlete}"
            );
            let stadium = sports.stadium_name();
            assert!(
                STADIUM_OPENERS
                    .iter()
                    .any(|opener| stadium.starts_with(opener)),
                "bad stadium opener: {stadium}"
            );
            assert!(
                STADIUM_SUFFIXES
                    .iter()
                    .any(|suffix| stadium.ends_with(suffix)),
                "bad stadium suffix: {stadium}"
            );
        }
    }

    #[test]
    fn lists_are_deep_and_unique() {
        for list in [
            SPORTS,
            OLYMPIC_SPORTS,
            MARTIAL_ARTS,
            TEAM_PLACES,
            MASCOTS,
            ATHLETE_FIRST_NAMES,
            ATHLETE_LAST_NAMES,
            POSITIONS,
            STADIUM_OPENERS,
        ] {
            assert!(list.len() >= 40, "list too shallow: {}", list.len());
            let mut sorted: alloc::vec::Vec<&str> = list.to_vec();
            sorted.sort_unstable();
            sorted.dedup();
            assert_eq!(sorted.len(), list.len(), "duplicate entries in list");
        }
    }

    #[test]
    fn same_seed_same_sequence() {
        let mut rng_a = DeterministicRng::from_seed(123);
        let mut rng_b = DeterministicRng::from_seed(123);
        let mut a = Sports::new(&mut rng_a, Locale::default());
        let mut b = Sports::new(&mut rng_b, Locale::default());
        for _ in 0..50 {
            assert_eq!(a.sport(), b.sport());
            assert_eq!(a.team_name(), b.team_name());
            assert_eq!(a.athlete_name(), b.athlete_name());
            assert_eq!(a.stadium_name(), b.stadium_name());
        }
    }
}
