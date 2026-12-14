//! Food and drink: dishes, ingredients, produce, drinks, and
//! restaurant names.
//!
//! Locale handling: `dish()`, `recipe_name()`, and `restaurant_name()`
//! return Indonesian names for `id_ID` (e.g. `"Nasi Goreng"`,
//! `"Warung Sederhana"`) and English names otherwise. The remaining
//! methods always return English generic terms.
//!
//! Provenance: every list in this file is a curated set of common
//! generic culinary terms written for unifake, not copied from
//! incumbent faker libraries' lists. No brand, franchise, or
//! restaurant-chain names are included; restaurant names are composed
//! from generic words.

use crate::locale::Locale;
use crate::rng::DeterministicRng;
use crate::util::pick;
use alloc::format;
use alloc::string::String;

/// Dish names (English).
const DISHES: &[&str] = &[
    "Grilled Salmon",
    "Beef Stew",
    "Chicken Curry",
    "Vegetable Stir Fry",
    "Spaghetti Bolognese",
    "Mushroom Risotto",
    "Lamb Kebabs",
    "Fish and Chips",
    "Tomato Soup",
    "Caesar Salad",
    "Pancakes with Berries",
    "Avocado Toast",
    "Shrimp Pad Thai",
    "Beef Tacos",
    "Chicken Alfredo",
    "Egg Fried Rice",
    "Lentil Soup",
    "Grilled Cheese Sandwich",
    "Roast Chicken",
    "Pork Chops",
    "Vegetable Lasagna",
    "Chicken Tikka Masala",
    "Beef Burger",
    "Margherita Pizza",
    "Sushi Platter",
    "Ramen Bowl",
    "Greek Salad",
    "Hummus and Pita",
    "Falafel Wrap",
    "Burrito Bowl",
    "Chicken Quesadilla",
    "Salmon Poke Bowl",
    "Mushroom Omelette",
    "Beef Pho",
    "Pork Dumplings",
    "Chicken Shawarma",
    "Eggplant Parmesan",
    "Seafood Paella",
    "Turkey Meatballs",
    "Spinach Quiche",
    "Butternut Squash Soup",
    "Grilled Vegetable Platter",
    "Chicken Biryani",
    "Beef Rendang",
    "Tofu Stir Fry",
    "Crab Cakes",
    "Lamb Curry",
    "Vegetable Curry",
    "Chicken Noodle Soup",
    "Beef Stroganoff",
    "Garlic Butter Shrimp",
    "Herb Roasted Potatoes",
    "Chicken Caesar Wrap",
    "Tuna Salad",
    "Vegetable Frittata",
    "Pork Ramen",
    "Chicken Satay",
    "Beef Chili",
    "Mushroom Pasta",
    "Grilled Tofu Skewers",
];

/// Dish names in Indonesian, for `id_ID`.
const ID_DISHES: &[&str] = &[
    "Nasi Goreng",
    "Mie Goreng",
    "Sate Ayam",
    "Rendang Sapi",
    "Soto Ayam",
    "Bakso Sapi",
    "Gado-gado",
    "Nasi Uduk",
    "Ayam Goreng",
    "Ikan Bakar",
    "Sayur Asem",
    "Sayur Lodeh",
    "Opor Ayam",
    "Rawon",
    "Sop Buntut",
    "Nasi Padang",
    "Pecel Lele",
    "Ayam Bakar",
    "Telur Balado",
    "Tempe Orek",
    "Tahu Gejrot",
    "Ketoprak",
    "Lontong Sayur",
    "Bubur Ayam",
    "Nasi Kuning",
    "Mie Ayam",
    "Capcay Sayur",
    "Fuyunghai",
    "Kwetiau Goreng",
    "Bihun Goreng",
    "Sate Kambing",
    "Gulai Kambing",
    "Ayam Rica-rica",
    "Ikan Asam Pedas",
    "Udang Saus Padang",
    "Cumi Goreng Tepung",
    "Pepes Ikan",
    "Semur Daging",
    "Perkedel Kentang",
    "Sambal Goreng Ati",
    "Nasi Liwet",
    "Ayam Taliwang",
    "Bebek Betutu",
    "Lawar Bali",
    "Soto Betawi",
    "Kerak Telor",
    "Asinan Betawi",
    "Pempek Palembang",
    "Tekwan",
    "Mie Celor",
];

/// Ingredient names (English).
const INGREDIENTS: &[&str] = &[
    "All-purpose Flour",
    "Granulated Sugar",
    "Brown Sugar",
    "Butter",
    "Olive Oil",
    "Vegetable Oil",
    "Eggs",
    "Milk",
    "Heavy Cream",
    "Greek Yogurt",
    "Chicken Breast",
    "Ground Beef",
    "Salmon Fillet",
    "Shrimp",
    "Tofu",
    "Rice",
    "Pasta",
    "Quinoa",
    "Oats",
    "Bread Crumbs",
    "Garlic",
    "Onion",
    "Ginger",
    "Lemon Juice",
    "Soy Sauce",
    "Tomato Paste",
    "Coconut Milk",
    "Peanut Butter",
    "Honey",
    "Maple Syrup",
    "Baking Powder",
    "Baking Soda",
    "Vanilla Extract",
    "Cocoa Powder",
    "Cornstarch",
    "Yeast",
    "Cheddar Cheese",
    "Parmesan Cheese",
    "Cream Cheese",
    "Sour Cream",
    "Almonds",
    "Walnuts",
    "Cashews",
    "Raisins",
    "Dried Cranberries",
    "Chocolate Chips",
    "Rolled Oats",
    "Chickpeas",
    "Black Beans",
    "Lentils",
    "Bell Pepper",
    "Zucchini",
    "Spinach",
    "Kale",
    "Carrots",
    "Celery",
    "Mushrooms",
    "Tomatoes",
    "Potatoes",
    "Sweet Potatoes",
];

/// Fruit names (English).
const FRUITS: &[&str] = &[
    "Apple",
    "Banana",
    "Orange",
    "Mango",
    "Pineapple",
    "Strawberry",
    "Blueberry",
    "Raspberry",
    "Blackberry",
    "Grape",
    "Watermelon",
    "Cantaloupe",
    "Honeydew Melon",
    "Peach",
    "Pear",
    "Plum",
    "Cherry",
    "Kiwi",
    "Papaya",
    "Guava",
    "Dragon Fruit",
    "Passion Fruit",
    "Lychee",
    "Rambutan",
    "Durian",
    "Mangosteen",
    "Avocado",
    "Lemon",
    "Lime",
    "Grapefruit",
    "Pomegranate",
    "Fig",
    "Date",
    "Apricot",
    "Nectarine",
    "Coconut",
    "Persimmon",
    "Quince",
    "Tangerine",
    "Clementine",
    "Cranberry",
    "Gooseberry",
    "Currant",
    "Elderberry",
    "Huckleberry",
    "Boysenberry",
    "Plantain",
    "Jackfruit",
    "Breadfruit",
    "Star Fruit",
];

/// Vegetable names (English).
const VEGETABLES: &[&str] = &[
    "Carrot",
    "Broccoli",
    "Cauliflower",
    "Spinach",
    "Kale",
    "Lettuce",
    "Cucumber",
    "Tomato",
    "Bell Pepper",
    "Zucchini",
    "Eggplant",
    "Potato",
    "Sweet Potato",
    "Onion",
    "Garlic",
    "Green Beans",
    "Peas",
    "Corn",
    "Asparagus",
    "Brussels Sprouts",
    "Cabbage",
    "Celery",
    "Radish",
    "Beetroot",
    "Turnip",
    "Parsnip",
    "Leek",
    "Shallot",
    "Okra",
    "Artichoke",
    "Butternut Squash",
    "Acorn Squash",
    "Pumpkin",
    "Mushroom",
    "Bok Choy",
    "Arugula",
    "Swiss Chard",
    "Collard Greens",
    "Watercress",
    "Endive",
    "Fennel",
    "Kohlrabi",
    "Rutabaga",
    "Yam",
    "Cassava",
    "Taro",
    "Bamboo Shoots",
    "Bean Sprouts",
    "Snow Peas",
    "Edamame",
];

/// Spice and herb names (English).
const SPICES: &[&str] = &[
    "Black Pepper",
    "Sea Salt",
    "Paprika",
    "Smoked Paprika",
    "Cumin",
    "Coriander",
    "Turmeric",
    "Cinnamon",
    "Nutmeg",
    "Cloves",
    "Cardamom",
    "Ginger Powder",
    "Garlic Powder",
    "Onion Powder",
    "Chili Powder",
    "Cayenne Pepper",
    "Red Pepper Flakes",
    "Oregano",
    "Basil",
    "Thyme",
    "Rosemary",
    "Sage",
    "Bay Leaves",
    "Parsley",
    "Cilantro",
    "Dill",
    "Mint",
    "Tarragon",
    "Marjoram",
    "Fennel Seeds",
    "Mustard Seeds",
    "Cumin Seeds",
    "Sesame Seeds",
    "Poppy Seeds",
    "Caraway Seeds",
    "Anise",
    "Star Anise",
    "Saffron",
    "Vanilla Bean",
    "Curry Powder",
    "Garam Masala",
    "Five Spice Powder",
    "Herbes de Provence",
    "Italian Seasoning",
    "Old Bay Seasoning",
    "Za'atar",
    "Sumac",
    "Fenugreek",
    "Asafoetida",
    "Lemongrass",
];

/// Drink names (English, generic).
const DRINKS: &[&str] = &[
    "Orange Juice",
    "Apple Juice",
    "Lemonade",
    "Iced Tea",
    "Sweet Tea",
    "Sparkling Water",
    "Mineral Water",
    "Coconut Water",
    "Mango Smoothie",
    "Berry Smoothie",
    "Green Smoothie",
    "Chocolate Milk",
    "Almond Milk",
    "Oat Milk",
    "Soy Milk",
    "Hot Chocolate",
    "Ginger Ale",
    "Root Beer",
    "Cream Soda",
    "Cola",
    "Tonic Water",
    "Soda Water",
    "Fruit Punch",
    "Pineapple Juice",
    "Cranberry Juice",
    "Grapefruit Juice",
    "Tomato Juice",
    "Carrot Juice",
    "Watermelon Juice",
    "Sugarcane Juice",
    "Tamarind Drink",
    "Hibiscus Tea",
    "Chamomile Tea",
    "Peppermint Tea",
    "Matcha Latte",
    "Turmeric Latte",
    "Golden Milk",
    "Kombucha",
    "Kefir",
    "Lassi",
    "Milkshake",
    "Vanilla Milkshake",
    "Strawberry Milkshake",
    "Espresso Tonic",
    "Cold Brew",
    "Iced Latte",
    "Cappuccino",
    "Americano",
    "Mocha",
    "Affogato",
];

/// Coffee preparations and styles (generic, no brands).
const COFFEES: &[&str] = &[
    "Espresso",
    "Double Espresso",
    "Americano",
    "Cappuccino",
    "Caffe Latte",
    "Flat White",
    "Cortado",
    "Macchiato",
    "Mocha",
    "Affogato",
    "Cold Brew",
    "Iced Coffee",
    "Iced Latte",
    "Turkish Coffee",
    "Vietnamese Iced Coffee",
    "French Press Coffee",
    "Pour Over Coffee",
    "Drip Coffee",
    "Filter Coffee",
    "Moka Pot Coffee",
    "Espresso Romano",
    "Cafe con Leche",
    "Cafe au Lait",
    "Irish Coffee",
    "Vienna Coffee",
    "Ristretto",
    "Lungo",
    "Galao",
    "Cafe Bombon",
    "Espresso Tonic",
    "Coconut Coffee",
    "Egg Coffee",
    "Spiced Coffee",
    "Honey Latte",
    "Vanilla Latte",
    "Caramel Latte",
    "Hazelnut Latte",
    "Cinnamon Latte",
    "Oat Milk Latte",
    "Almond Milk Cappuccino",
];

/// Tea varieties and preparations (generic, no brands).
const TEAS: &[&str] = &[
    "Green Tea",
    "Black Tea",
    "White Tea",
    "Oolong Tea",
    "Pu-erh Tea",
    "Matcha",
    "Sencha",
    "Genmaicha",
    "Hojicha",
    "Jasmine Tea",
    "Chamomile Tea",
    "Peppermint Tea",
    "Ginger Tea",
    "Hibiscus Tea",
    "Rooibos Tea",
    "Chai Tea",
    "Masala Chai",
    "Earl Grey",
    "English Breakfast Tea",
    "Darjeeling Tea",
    "Assam Tea",
    "Ceylon Tea",
    "Lapsang Souchong",
    "Gunpowder Tea",
    "Dragon Well Tea",
    "Tieguanyin",
    "Silver Needle Tea",
    "Chrysanthemum Tea",
    "Barley Tea",
    "Corn Silk Tea",
    "Lemongrass Tea",
    "Turmeric Tea",
    "Fennel Tea",
    "Licorice Tea",
    "Nettle Tea",
    "Dandelion Tea",
    "Rosehip Tea",
    "Lavender Tea",
    "Butterfly Pea Tea",
    "Bubble Tea",
];

/// Beer styles (generic style names, no brands).
const BEER_STYLES: &[&str] = &[
    "Pale Ale",
    "India Pale Ale",
    "Double IPA",
    "Session IPA",
    "Hazy IPA",
    "American Pale Ale",
    "Amber Ale",
    "Brown Ale",
    "Porter",
    "Stout",
    "Imperial Stout",
    "Oatmeal Stout",
    "Milk Stout",
    "Pilsner",
    "German Pilsner",
    "Czech Pilsner",
    "Helles Lager",
    "Dunkel Lager",
    "Marzen",
    "Bock",
    "Doppelbock",
    "Weizenbock",
    "Hefeweizen",
    "Witbier",
    "Belgian Tripel",
    "Belgian Dubbel",
    "Saison",
    "Farmhouse Ale",
    "Sour Ale",
    "Gose",
    "Berliner Weisse",
    "Lambic",
    "Flanders Red Ale",
    "Barleywine",
    "Wheat Beer",
    "Cream Ale",
    "Kolsch",
    "Altbier",
    "Rye Beer",
    "Smoked Beer",
];

/// Wine styles and grape varieties (generic, no brands or estates).
const WINE_STYLES: &[&str] = &[
    "Cabernet Sauvignon",
    "Merlot",
    "Pinot Noir",
    "Syrah",
    "Shiraz",
    "Malbec",
    "Tempranillo",
    "Sangiovese",
    "Nebbiolo",
    "Zinfandel",
    "Grenache",
    "Mourvedre",
    "Chardonnay",
    "Sauvignon Blanc",
    "Riesling",
    "Pinot Grigio",
    "Pinot Gris",
    "Viognier",
    "Chenin Blanc",
    "Gewurztraminer",
    "Albarino",
    "Verdejo",
    "Grillo",
    "Moscato",
    "Prosecco",
    "Champagne",
    "Cava",
    "Sparkling Rose",
    "Dry Rose",
    "Sweet Rose",
    "Port",
    "Sherry",
    "Madeira",
    "Marsala",
    "Ice Wine",
    "Late Harvest Riesling",
    "Orange Wine",
    "Pet-nat",
    "Blanc de Blancs",
    "Blanc de Noirs",
];

/// Cheese varieties (generic names).
const CHEESES: &[&str] = &[
    "Cheddar",
    "Mozzarella",
    "Parmesan",
    "Brie",
    "Camembert",
    "Gouda",
    "Edam",
    "Swiss Cheese",
    "Gruyere",
    "Emmental",
    "Provolone",
    "Monterey Jack",
    "Pepper Jack",
    "Colby",
    "Havarti",
    "Fontina",
    "Asiago",
    "Pecorino Romano",
    "Manchego",
    "Feta",
    "Halloumi",
    "Ricotta",
    "Mascarpone",
    "Cream Cheese",
    "Cottage Cheese",
    "Goat Cheese",
    "Blue Cheese",
    "Gorgonzola",
    "Roquefort",
    "Stilton",
    "Limburger",
    "Munster",
    "Taleggio",
    "Reblochon",
    "Comte",
    "Jarlsberg",
    "Mahón",
    "Idiazabal",
    "Cotija",
    "Queso Fresco",
    "Paneer",
    "Burrata",
    "Stracciatella",
    "Scamorza",
    "Caciocavallo",
    "Raclette",
    "Tete de Moine",
    "Mimolette",
    "Chaource",
    "Epoisses",
];

/// Dessert names (English, generic).
const DESSERTS: &[&str] = &[
    "Chocolate Cake",
    "Cheesecake",
    "Apple Pie",
    "Blueberry Muffin",
    "Banana Bread",
    "Brownie",
    "Chocolate Chip Cookie",
    "Oatmeal Cookie",
    "Sugar Cookie",
    "Macaron",
    "Eclair",
    "Croissant",
    "Danish Pastry",
    "Cinnamon Roll",
    "Donut",
    "Cupcake",
    "Red Velvet Cake",
    "Carrot Cake",
    "Lemon Tart",
    "Key Lime Pie",
    "Pecan Pie",
    "Pumpkin Pie",
    "Tiramisu",
    "Panna Cotta",
    "Creme Brulee",
    "Chocolate Mousse",
    "Vanilla Ice Cream",
    "Chocolate Ice Cream",
    "Strawberry Sorbet",
    "Mango Sorbet",
    "Rice Pudding",
    "Bread Pudding",
    "Fruit Salad",
    "Pavlova",
    "Baklava",
    "Churros",
    "Beignet",
    "Cannoli",
    "Profiterole",
    "Mille-feuille",
    "Opera Cake",
    "Black Forest Cake",
    "Angel Food Cake",
    "Pound Cake",
    "Sponge Cake",
    "Fruit Tart",
    "Custard Tart",
    "Egg Tart",
    "Mochi",
    "Pudding Cup",
];

/// Restaurant name openers (English, generic).
const RESTAURANT_OPENERS: &[&str] = &[
    "The Golden",
    "The Rustic",
    "The Cozy",
    "The Little",
    "The Blue",
    "The Green",
    "The Red",
    "The Silver",
    "The Happy",
    "The Hungry",
    "The Wandering",
    "The Salted",
    "The Smoky",
    "The Fresh",
    "The Old",
    "The New",
    "The Wild",
    "The Gentle",
    "The Bright",
    "The Quiet",
    "The Wooden",
    "The Marble",
    "The Copper",
    "The Velvet",
    "The Amber",
    "The Ivory",
    "The Olive",
    "The Cedar",
    "The Willow",
    "The Maple",
];

/// Restaurant name nouns (English, generic).
const RESTAURANT_NOUNS: &[&str] = &[
    "Fork",
    "Spoon",
    "Table",
    "Kitchen",
    "Bistro",
    "Diner",
    "Grill",
    "Tavern",
    "Cafe",
    "Bakery",
    "Eatery",
    "Cantina",
    "Brasserie",
    "Trattoria",
    "Smokehouse",
    "Steakhouse",
    "Noodle House",
    "Dumpling House",
    "Curry House",
    "Tea House",
    "Garden",
    "Orchard",
    "Harbor",
    "Meadow",
    "Corner",
    "Lantern",
    "Oven",
    "Pantry",
    "Market",
    "Terrace",
];

/// Restaurant name openers in Indonesian, for `id_ID` (generic).
const ID_RESTAURANT_OPENERS: &[&str] = &[
    "Warung",
    "Rumah Makan",
    "Kedai",
    "Dapur",
    "Pondok",
    "Saung",
    "Warung Makan",
    "Depot",
    "Resto",
    "Kafe",
    "Angkringan",
    "Lesehan",
    "Warung Kopi",
    "Kedai Kopi",
    "Dapur Mama",
    "Warung Bu",
    "Warung Pak",
    "Rumah Makan Padang",
    "Warung Sunda",
    "Warung Jawa",
];

/// Restaurant name nouns in Indonesian, for `id_ID` (generic words).
const ID_RESTAURANT_NOUNS: &[&str] = &[
    "Sederhana",
    "Barokah",
    "Makmur",
    "Sejahtera",
    "Nusantara",
    "Berkah",
    "Rasa",
    "Selera",
    "Nikmat",
    "Lezat",
    "Sari Rasa",
    "Bina Rasa",
    "Citra Rasa",
    "Aroma",
    "Sedap",
    "Mantap",
    "Jaya",
    "Maju",
    "Indah",
    "Asri",
    "Bambu",
    "Kelapa",
    "Padi",
    "Sawah",
    "Pantai",
    "Gunung",
    "Danau",
    "Sungai",
    "Taman",
    "Kampung",
];

/// Recipe name adjectives (English).
const RECIPE_ADJECTIVES: &[&str] = &[
    "Classic",
    "Rustic",
    "Creamy",
    "Spicy",
    "Savory",
    "Hearty",
    "Light",
    "Rich",
    "Tangy",
    "Smoky",
    "Herbed",
    "Garlicky",
    "Zesty",
    "Comforting",
    "Wholesome",
    "Golden",
    "Crispy",
    "Tender",
    "Fragrant",
    "Homestyle",
];

/// Recipe name adjectives in Indonesian, for `id_ID`.
const ID_RECIPE_ADJECTIVES: &[&str] = &[
    "Spesial",
    "Istimewa",
    "Tradisional",
    "Rumahan",
    "Pedas",
    "Gurih",
    "Manis",
    "Asam Pedas",
    "Bumbu Kuning",
    "Bumbu Merah",
    "Santan",
    "Bakar",
    "Goreng",
    "Kukus",
    "Rebus",
    "Tumis",
    "Kuah",
    "Kering",
    "Basah",
    "Komplit",
];

/// Food generator. Obtain via the `Faker` accessor for this module.
#[derive(Debug)]
#[allow(clippy::module_name_repetitions)]
pub struct Food<'a> {
    rng: &'a mut DeterministicRng,
    locale: Locale,
}

impl<'a> Food<'a> {
    pub(crate) fn new(rng: &'a mut DeterministicRng, locale: Locale) -> Self {
        Self { rng, locale }
    }

    /// A dish name, e.g. `"Grilled Salmon"` or, for `id_ID`,
    /// `"Nasi Goreng"`.
    #[must_use]
    pub fn dish(&mut self) -> &'static str {
        match self.locale.code() {
            "id_ID" => pick(self.rng, ID_DISHES),
            _ => pick(self.rng, DISHES),
        }
    }

    /// An ingredient name, e.g. `"Coconut Milk"`.
    #[must_use]
    pub fn ingredient(&mut self) -> &'static str {
        pick(self.rng, INGREDIENTS)
    }

    /// A fruit name, e.g. `"Dragon Fruit"`.
    #[must_use]
    pub fn fruit(&mut self) -> &'static str {
        pick(self.rng, FRUITS)
    }

    /// A vegetable name, e.g. `"Butternut Squash"`.
    #[must_use]
    pub fn vegetable(&mut self) -> &'static str {
        pick(self.rng, VEGETABLES)
    }

    /// A spice or herb name, e.g. `"Smoked Paprika"`.
    #[must_use]
    pub fn spice(&mut self) -> &'static str {
        pick(self.rng, SPICES)
    }

    /// A (mostly non-alcoholic) drink name, e.g. `"Mango Smoothie"`.
    #[must_use]
    pub fn drink(&mut self) -> &'static str {
        pick(self.rng, DRINKS)
    }

    /// A coffee preparation, e.g. `"Flat White"`.
    #[must_use]
    pub fn coffee(&mut self) -> &'static str {
        pick(self.rng, COFFEES)
    }

    /// A tea variety or preparation, e.g. `"Jasmine Tea"`.
    #[must_use]
    pub fn tea(&mut self) -> &'static str {
        pick(self.rng, TEAS)
    }

    /// A beer style, e.g. `"Hazy IPA"`.
    #[must_use]
    pub fn beer_style(&mut self) -> &'static str {
        pick(self.rng, BEER_STYLES)
    }

    /// A wine style or grape variety, e.g. `"Pinot Noir"`.
    #[must_use]
    pub fn wine_style(&mut self) -> &'static str {
        pick(self.rng, WINE_STYLES)
    }

    /// A cheese variety, e.g. `"Gruyere"`.
    #[must_use]
    pub fn cheese(&mut self) -> &'static str {
        pick(self.rng, CHEESES)
    }

    /// A dessert name, e.g. `"Chocolate Cake"`.
    #[must_use]
    pub fn dessert(&mut self) -> &'static str {
        pick(self.rng, DESSERTS)
    }

    /// A composed restaurant name from generic words, e.g.
    /// `"The Golden Fork"` or, for `id_ID`, `"Warung Sederhana"`.
    /// Never a real chain or franchise name.
    #[must_use]
    pub fn restaurant_name(&mut self) -> String {
        if self.locale.code() == "id_ID" {
            let opener = pick(self.rng, ID_RESTAURANT_OPENERS);
            let noun = pick(self.rng, ID_RESTAURANT_NOUNS);
            format!("{opener} {noun}")
        } else {
            let opener = pick(self.rng, RESTAURANT_OPENERS);
            let noun = pick(self.rng, RESTAURANT_NOUNS);
            format!("{opener} {noun}")
        }
    }

    /// A recipe title: adjective plus dish, e.g.
    /// `"Creamy Mushroom Risotto"` or, for `id_ID`,
    /// `"Nasi Goreng Spesial"`.
    #[must_use]
    pub fn recipe_name(&mut self) -> String {
        if self.locale.code() == "id_ID" {
            let dish = pick(self.rng, ID_DISHES);
            let adjective = pick(self.rng, ID_RECIPE_ADJECTIVES);
            format!("{dish} {adjective}")
        } else {
            let adjective = pick(self.rng, RECIPE_ADJECTIVES);
            let dish = pick(self.rng, DISHES);
            format!("{adjective} {dish}")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Food, BEER_STYLES, CHEESES, COFFEES, DESSERTS, DISHES, DRINKS, FRUITS, INGREDIENTS,
        RESTAURANT_NOUNS, RESTAURANT_OPENERS, SPICES, TEAS, VEGETABLES, WINE_STYLES,
    };
    use crate::locale::Locale;
    use crate::rng::DeterministicRng;

    #[cfg(feature = "locale-en-us")]
    #[test]
    fn picks_come_from_their_lists() {
        let mut rng = DeterministicRng::from_seed(42);
        let mut food = Food::new(&mut rng, Locale::default());
        for _ in 0..300 {
            assert!(DISHES.contains(&food.dish()));
            assert!(INGREDIENTS.contains(&food.ingredient()));
            assert!(FRUITS.contains(&food.fruit()));
            assert!(VEGETABLES.contains(&food.vegetable()));
            assert!(SPICES.contains(&food.spice()));
            assert!(DRINKS.contains(&food.drink()));
            assert!(COFFEES.contains(&food.coffee()));
            assert!(TEAS.contains(&food.tea()));
            assert!(BEER_STYLES.contains(&food.beer_style()));
            assert!(WINE_STYLES.contains(&food.wine_style()));
            assert!(CHEESES.contains(&food.cheese()));
            assert!(DESSERTS.contains(&food.dessert()));
        }
    }

    #[cfg(feature = "locale-en-us")]
    #[test]
    fn composed_names_are_well_formed() {
        let mut rng = DeterministicRng::from_seed(7);
        let mut food = Food::new(&mut rng, Locale::default());
        for _ in 0..300 {
            let restaurant = food.restaurant_name();
            assert!(
                RESTAURANT_OPENERS
                    .iter()
                    .any(|opener| restaurant.starts_with(opener)),
                "bad restaurant opener: {restaurant}"
            );
            assert!(
                RESTAURANT_NOUNS
                    .iter()
                    .any(|noun| restaurant.ends_with(noun)),
                "bad restaurant noun: {restaurant}"
            );
            let recipe = food.recipe_name();
            assert!(
                DISHES.iter().any(|dish| recipe.ends_with(dish)),
                "recipe does not end with a dish: {recipe}"
            );
        }
    }

    #[test]
    fn lists_are_deep_and_unique() {
        for list in [
            DISHES,
            INGREDIENTS,
            FRUITS,
            VEGETABLES,
            SPICES,
            DRINKS,
            COFFEES,
            TEAS,
            BEER_STYLES,
            WINE_STYLES,
            CHEESES,
            DESSERTS,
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
        let mut a = Food::new(&mut rng_a, Locale::default());
        let mut b = Food::new(&mut rng_b, Locale::default());
        for _ in 0..50 {
            assert_eq!(a.dish(), b.dish());
            assert_eq!(a.restaurant_name(), b.restaurant_name());
            assert_eq!(a.recipe_name(), b.recipe_name());
        }
    }
}
