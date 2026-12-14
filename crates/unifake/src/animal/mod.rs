//! Animals: common names by group, pet names, and scientific names.
//!
//! Locale handling: `animal()` returns Indonesian common names for
//! `id_ID` and English common names otherwise; the group-specific
//! methods (`mammal()`, `bird()`, ...) always return English names.
//!
//! Provenance: every list in this file is a curated set of common
//! generic animal terms written for unifake, not copied from incumbent
//! faker libraries' lists. `scientific_name()` combines a real genus
//! name with a common Latin epithet, so the result is a plausible
//! binomial that is not guaranteed to be a real species.

use crate::locale::Locale;
use crate::rng::DeterministicRng;
use crate::util::pick;
use alloc::format;
use alloc::string::String;

/// Mammal common names (English).
const MAMMALS: &[&str] = &[
    "African Elephant",
    "Alpaca",
    "American Bison",
    "Arctic Fox",
    "Baboon",
    "Badger",
    "Bat",
    "Beaver",
    "Bengal Tiger",
    "Black Bear",
    "Blue Whale",
    "Bobcat",
    "Brown Bear",
    "Camel",
    "Capybara",
    "Cheetah",
    "Chimpanzee",
    "Chinchilla",
    "Coyote",
    "Deer",
    "Dolphin",
    "Donkey",
    "Ferret",
    "Giraffe",
    "Goat",
    "Gorilla",
    "Gray Wolf",
    "Grizzly Bear",
    "Groundhog",
    "Hedgehog",
    "Hippopotamus",
    "Horse",
    "Hyena",
    "Jaguar",
    "Kangaroo",
    "Koala",
    "Lemur",
    "Leopard",
    "Lion",
    "Llama",
    "Lynx",
    "Meerkat",
    "Moose",
    "Mountain Goat",
    "Mouse",
    "Narwhal",
    "Ocelot",
    "Okapi",
    "Opossum",
    "Orangutan",
    "Otter",
    "Panda",
    "Platypus",
    "Polar Bear",
    "Porcupine",
    "Prairie Dog",
    "Rabbit",
    "Raccoon",
    "Red Fox",
    "Red Panda",
    "Reindeer",
    "Rhinoceros",
    "River Otter",
    "Sea Lion",
    "Seal",
    "Skunk",
    "Sloth",
    "Snow Leopard",
    "Squirrel",
    "Warthog",
    "Water Buffalo",
    "Weasel",
    "White-tailed Deer",
    "Wildebeest",
    "Wombat",
    "Yak",
    "Zebra",
    "Armadillo",
    "Cougar",
    "Mole",
];

/// Bird common names (English).
const BIRDS: &[&str] = &[
    "Albatross",
    "American Robin",
    "Atlantic Puffin",
    "Bald Eagle",
    "Barn Owl",
    "Blue Jay",
    "Bluebird",
    "Cardinal",
    "Cassowary",
    "Chickadee",
    "Condor",
    "Crow",
    "Cuckoo",
    "Downy Woodpecker",
    "Emu",
    "Falcon",
    "Flamingo",
    "Goldfinch",
    "Great Horned Owl",
    "Hawk",
    "Heron",
    "Hummingbird",
    "Kestrel",
    "Kingfisher",
    "Kiwi",
    "Macaw",
    "Magpie",
    "Mallard",
    "Mockingbird",
    "Nightingale",
    "Osprey",
    "Ostrich",
    "Parrot",
    "Peacock",
    "Pelican",
    "Penguin",
    "Peregrine Falcon",
    "Pigeon",
    "Quail",
    "Raven",
    "Red-tailed Hawk",
    "Roadrunner",
    "Seagull",
    "Snowy Owl",
    "Sparrow",
    "Stork",
    "Swallow",
    "Swan",
    "Toucan",
    "Turkey",
    "Vulture",
    "Woodpecker",
    "Wren",
    "Yellow Warbler",
    "Crane",
    "Goose",
    "Ibis",
    "Kookaburra",
    "Loon",
    "Merganser",
];

/// Fish common names (English).
const FISH: &[&str] = &[
    "Angelfish",
    "Atlantic Salmon",
    "Barracuda",
    "Bass",
    "Blue Tang",
    "Bluefin Tuna",
    "Catfish",
    "Clownfish",
    "Cod",
    "Coelacanth",
    "Eel",
    "Flounder",
    "Goldfish",
    "Great White Shark",
    "Grouper",
    "Guppy",
    "Halibut",
    "Hammerhead Shark",
    "Herring",
    "Koi",
    "Lionfish",
    "Mackerel",
    "Manta Ray",
    "Marlin",
    "Minnow",
    "Moray Eel",
    "Perch",
    "Pike",
    "Piranha",
    "Pufferfish",
    "Rainbow Trout",
    "Red Snapper",
    "Sailfish",
    "Salmon",
    "Sardine",
    "Sea Bass",
    "Seahorse",
    "Shark",
    "Stingray",
    "Sturgeon",
    "Sunfish",
    "Swordfish",
    "Tetra",
    "Tilapia",
    "Trout",
    "Tuna",
    "Walleye",
    "Whale Shark",
    "Yellowfin Tuna",
    "Zebrafish",
    "Anchovy",
    "Carp",
    "Chub",
    "Dace",
    "Gar",
    "Haddock",
    "Mahi-mahi",
    "Opah",
    "Pollock",
    "Turbot",
];

/// Insect common names (English).
const INSECTS: &[&str] = &[
    "Ant",
    "Aphid",
    "Atlas Moth",
    "Bee",
    "Beetle",
    "Black Widow Spider",
    "Bumblebee",
    "Butterfly",
    "Caterpillar",
    "Centipede",
    "Cicada",
    "Cockroach",
    "Cricket",
    "Damselfly",
    "Dragonfly",
    "Earwig",
    "Fire Ant",
    "Firefly",
    "Flea",
    "Fly",
    "Grasshopper",
    "Honeybee",
    "Hornet",
    "Housefly",
    "June Bug",
    "Katydid",
    "Ladybug",
    "Leafcutter Ant",
    "Locust",
    "Luna Moth",
    "Mantis",
    "Mayfly",
    "Millipede",
    "Monarch Butterfly",
    "Mosquito",
    "Moth",
    "Orb Weaver",
    "Pill Bug",
    "Praying Mantis",
    "Scarab Beetle",
    "Silverfish",
    "Spider",
    "Stag Beetle",
    "Stick Insect",
    "Tarantula",
    "Termite",
    "Tick",
    "Wasp",
    "Water Strider",
    "Weevil",
    "Yellow Jacket",
    "Carpenter Ant",
    "Cabbage White",
    "Crane Fly",
    "Dung Beetle",
    "Fritillary",
    "Glowworm",
    "Harvestman",
    "Lacewing",
    "Midge",
];

/// Reptile and amphibian common names (English).
const REPTILES_AND_AMPHIBIANS: &[&str] = &[
    "Alligator",
    "Anole",
    "Axolotl",
    "Boa Constrictor",
    "Box Turtle",
    "Bullfrog",
    "Caecilian",
    "Chameleon",
    "Cobra",
    "Crocodile",
    "Diamondback Rattlesnake",
    "Fire Salamander",
    "Garter Snake",
    "Gecko",
    "Gila Monster",
    "Glass Frog",
    "Green Iguana",
    "Hellbender",
    "Horned Lizard",
    "Iguana",
    "King Cobra",
    "Komodo Dragon",
    "Leatherback Turtle",
    "Monitor Lizard",
    "Mudskipper",
    "Newt",
    "Painted Turtle",
    "Poison Dart Frog",
    "Python",
    "Rattlesnake",
    "Red-eyed Tree Frog",
    "Salamander",
    "Sea Turtle",
    "Sidewinder",
    "Skink",
    "Snapping Turtle",
    "Tortoise",
    "Tree Frog",
    "Viper",
    "Water Moccasin",
    "American Toad",
    "Basilisk",
    "Caiman",
    "Chuckwalla",
    "Coral Snake",
    "Fence Lizard",
    "Gopher Tortoise",
    "Mudpuppy",
    "Spadefoot Toad",
    "Whiptail Lizard",
];

/// Animal common names in Indonesian, for `id_ID`.
const ID_ANIMALS: &[&str] = &[
    "Anjing",
    "Kucing",
    "Kuda",
    "Sapi",
    "Kambing",
    "Domba",
    "Ayam",
    "Bebek",
    "Ikan Mas",
    "Gajah",
    "Harimau",
    "Singa",
    "Beruang",
    "Rusa",
    "Kancil",
    "Monyet",
    "Orangutan",
    "Badak",
    "Kerbau",
    "Babi Hutan",
    "Kura-kura",
    "Ular",
    "Buaya",
    "Katak",
    "Kupu-kupu",
    "Lebah",
    "Semut",
    "Capung",
    "Burung Hantu",
    "Elang",
    "Merpati",
    "Kakaktua",
    "Cendrawasih",
    "Komodo",
    "Banteng",
    "Anoa",
    "Babirusa",
    "Bekantan",
    "Kuskus",
    "Lutung",
    "Macan Tutul",
    "Musang",
    "Landak",
    "Trenggiling",
    "Kelelawar",
    "Tupai",
    "Kelinci",
    "Tikus",
    "Cicak",
    "Tokek",
];

/// Pet names (curated common given names for pets).
const PET_NAMES: &[&str] = &[
    "Buddy", "Bella", "Charlie", "Luna", "Max", "Daisy", "Milo", "Ruby", "Rocky", "Molly", "Coco",
    "Leo", "Sadie", "Jack", "Lola", "Duke", "Zoe", "Bear", "Lily", "Zeus", "Rosie", "Oliver",
    "Pepper", "Archie", "Willow", "Toby", "Penny", "Oscar", "Hazel", "Simba", "Nala", "Finn",
    "Ivy", "Hugo", "Mabel", "Gus", "Olive", "Felix", "Cleo", "Remy", "Poppy", "Winston", "Maple",
    "Bruno", "Pearl", "Otis", "Violet", "Moose", "Ginger", "Bandit", "Shadow", "Oreo", "Biscuit",
    "Peanut", "Pumpkin", "Smokey", "Tiger", "Midnight", "Snowball", "Whiskers",
];

/// Broad animal groups, for `animal_type()`.
const ANIMAL_TYPES: &[&str] = &[
    "Mammal",
    "Bird",
    "Fish",
    "Insect",
    "Reptile",
    "Amphibian",
    "Arachnid",
    "Crustacean",
    "Mollusk",
    "Marsupial",
    "Rodent",
    "Primate",
    "Carnivore",
    "Herbivore",
    "Omnivore",
    "Nocturnal Animal",
    "Marine Mammal",
    "Bird of Prey",
    "Freshwater Fish",
    "Saltwater Fish",
];

/// Real genus names used as the first half of `scientific_name()`.
const GENERA: &[&str] = &[
    "Canis",
    "Felis",
    "Panthera",
    "Ursus",
    "Equus",
    "Bos",
    "Cervus",
    "Lepus",
    "Mus",
    "Rattus",
    "Aquila",
    "Bubo",
    "Corvus",
    "Anas",
    "Cygnus",
    "Falco",
    "Struthio",
    "Aptenodytes",
    "Salmo",
    "Thunnus",
    "Carcharodon",
    "Hippocampus",
    "Apis",
    "Formica",
    "Papilio",
    "Anopheles",
    "Crocodylus",
    "Python",
    "Rana",
    "Bufo",
    "Elephas",
    "Giraffa",
    "Hippopotamus",
    "Macropus",
    "Phascolarctos",
    "Vulpes",
    "Lutra",
    "Castor",
    "Sciurus",
    "Erinaceus",
    "Delphinus",
    "Balaenoptera",
    "Gorilla",
    "Pongo",
    "Lemur",
    "Ailurus",
    "Acinonyx",
    "Lynx",
    "Mustela",
    "Procyon",
];

/// Common Latin species epithets used as the second half of
/// `scientific_name()`.
const EPITHETS: &[&str] = &[
    "lupus",
    "familiaris",
    "major",
    "minor",
    "vulgaris",
    "sapiens",
    "africana",
    "asiatica",
    "americana",
    "europaea",
    "borealis",
    "australis",
    "albus",
    "niger",
    "ruber",
    "viridis",
    "aureus",
    "argenteus",
    "giganteus",
    "pygmaeus",
    "domesticus",
    "silvestris",
    "montanus",
    "marinus",
    "fluvialis",
    "lacustris",
    "arcticus",
    "tropicus",
    "orientalis",
    "occidentalis",
    "septentrionalis",
    "meridionalis",
    "longicaudus",
    "brevicaudus",
    "macrocephalus",
    "microcephalus",
    "velox",
    "ferox",
    "mitis",
    "placidus",
    "nocturnus",
    "diurnus",
    "altus",
    "profundus",
    "latus",
    "angustus",
    "gracilis",
    "robustus",
    "elegans",
    "mirabilis",
];

/// Animal generator. Obtain via the `Faker` accessor for this module.
#[derive(Debug)]
#[allow(clippy::module_name_repetitions)]
pub struct Animal<'a> {
    rng: &'a mut DeterministicRng,
    locale: Locale,
}

impl<'a> Animal<'a> {
    pub(crate) fn new(rng: &'a mut DeterministicRng, locale: Locale) -> Self {
        Self { rng, locale }
    }

    /// Any animal common name, e.g. `"Red Fox"` or, for `id_ID`,
    /// `"Harimau"`. English names are drawn from the mammal, bird,
    /// fish, insect, and reptile/amphibian lists.
    #[must_use]
    pub fn animal(&mut self) -> &'static str {
        match self.locale.code() {
            "id_ID" => pick(self.rng, ID_ANIMALS),
            _ => match self.rng.next_below(5) {
                0 => pick(self.rng, MAMMALS),
                1 => pick(self.rng, BIRDS),
                2 => pick(self.rng, FISH),
                3 => pick(self.rng, INSECTS),
                _ => pick(self.rng, REPTILES_AND_AMPHIBIANS),
            },
        }
    }

    /// A mammal common name, e.g. `"Capybara"`.
    #[must_use]
    pub fn mammal(&mut self) -> &'static str {
        pick(self.rng, MAMMALS)
    }

    /// A bird common name, e.g. `"Atlantic Puffin"`.
    #[must_use]
    pub fn bird(&mut self) -> &'static str {
        pick(self.rng, BIRDS)
    }

    /// A fish common name, e.g. `"Rainbow Trout"`.
    #[must_use]
    pub fn fish(&mut self) -> &'static str {
        pick(self.rng, FISH)
    }

    /// An insect (or other small arthropod) common name, e.g.
    /// `"Monarch Butterfly"`.
    #[must_use]
    pub fn insect(&mut self) -> &'static str {
        pick(self.rng, INSECTS)
    }

    /// A reptile or amphibian common name, e.g. `"Komodo Dragon"`.
    #[must_use]
    pub fn reptile_or_amphibian(&mut self) -> &'static str {
        pick(self.rng, REPTILES_AND_AMPHIBIANS)
    }

    /// A pet name, e.g. `"Biscuit"`.
    #[must_use]
    pub fn pet_name(&mut self) -> &'static str {
        pick(self.rng, PET_NAMES)
    }

    /// A broad animal group, e.g. `"Mammal"` or `"Bird of Prey"`.
    #[must_use]
    pub fn animal_type(&mut self) -> &'static str {
        pick(self.rng, ANIMAL_TYPES)
    }

    /// A plausible binomial scientific name: a real genus plus a
    /// common Latin epithet, e.g. `"Canis lupus"`. The combination is
    /// not guaranteed to be a real species.
    #[must_use]
    pub fn scientific_name(&mut self) -> String {
        let genus = pick(self.rng, GENERA);
        let epithet = pick(self.rng, EPITHETS);
        format!("{genus} {epithet}")
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Animal, ANIMAL_TYPES, BIRDS, EPITHETS, FISH, GENERA, INSECTS, MAMMALS, PET_NAMES,
        REPTILES_AND_AMPHIBIANS,
    };
    use crate::locale::Locale;
    use crate::rng::DeterministicRng;

    #[cfg(feature = "locale-en-us")]
    #[test]
    fn group_members_come_from_their_lists() {
        let mut rng = DeterministicRng::from_seed(42);
        let mut animal = Animal::new(&mut rng, Locale::default());
        for _ in 0..500 {
            assert!(MAMMALS.contains(&animal.mammal()));
            assert!(BIRDS.contains(&animal.bird()));
            assert!(FISH.contains(&animal.fish()));
            assert!(INSECTS.contains(&animal.insect()));
            assert!(REPTILES_AND_AMPHIBIANS.contains(&animal.reptile_or_amphibian()));
            assert!(PET_NAMES.contains(&animal.pet_name()));
            assert!(ANIMAL_TYPES.contains(&animal.animal_type()));
            let any = animal.animal();
            assert!(
                MAMMALS.contains(&any)
                    || BIRDS.contains(&any)
                    || FISH.contains(&any)
                    || INSECTS.contains(&any)
                    || REPTILES_AND_AMPHIBIANS.contains(&any),
                "animal() outside all groups: {any}"
            );
        }
    }

    #[test]
    fn scientific_name_is_a_binomial() {
        let mut rng = DeterministicRng::from_seed(7);
        let mut animal = Animal::new(&mut rng, Locale::default());
        for _ in 0..500 {
            let name = animal.scientific_name();
            let mut parts = name.split(' ');
            let genus = parts.next().unwrap_or_default();
            let epithet = parts.next().unwrap_or_default();
            assert!(parts.next().is_none(), "not a binomial: {name}");
            assert!(GENERA.contains(&genus), "unknown genus: {name}");
            assert!(EPITHETS.contains(&epithet), "unknown epithet: {name}");
            assert!(genus.starts_with(|c: char| c.is_ascii_uppercase()));
            assert!(epithet.chars().all(|c| c.is_ascii_lowercase()));
        }
    }

    #[test]
    fn lists_are_deep_and_unique() {
        for list in [
            MAMMALS,
            BIRDS,
            FISH,
            INSECTS,
            REPTILES_AND_AMPHIBIANS,
            PET_NAMES,
            GENERA,
            EPITHETS,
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
        let mut a = Animal::new(&mut rng_a, Locale::default());
        let mut b = Animal::new(&mut rng_b, Locale::default());
        for _ in 0..50 {
            assert_eq!(a.animal(), b.animal());
            assert_eq!(a.pet_name(), b.pet_name());
            assert_eq!(a.scientific_name(), b.scientific_name());
        }
    }
}
