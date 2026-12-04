use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Flight {
    pub code: String,
    pub airline: String,
    pub from: String,
    pub to: String,
    pub date: String,
    pub departs: String,
    pub arrives: String,
    pub price_usd: u32,
    pub seats_left: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Hotel {
    pub name: String,
    pub city: String,
    pub lake_view: bool,
    pub family_rooms: bool,
    pub price_per_night_usd: u32,
    pub rating: f32,
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Booking {
    pub reference: String,
    pub name: String,
    pub trip: String,
    pub travel_date: String,
    pub total_usd: u32,
    pub paid: bool,
}

#[derive(Debug, Deserialize)]
pub struct Catalog {
    pub flights: Vec<Flight>,
    pub hotels: Vec<Hotel>,
    pub bookings: Vec<Booking>,
}

pub fn catalog() -> &'static Catalog {
    static CATALOG: std::sync::OnceLock<Catalog> = std::sync::OnceLock::new();
    CATALOG.get_or_init(|| serde_json::from_str(include_str!("../data/catalog.json")).expect("data/catalog.json is the catalog"))
}

pub fn same(a: &str, b: &str) -> bool {
    a.trim().eq_ignore_ascii_case(b.trim())
}

pub fn city_of(said: &str) -> String {
    match said.trim().to_ascii_lowercase().as_str() {
        "ktm" | "kathmandu" => "Kathmandu".into(),
        "pkr" | "pokhara" | "pokaro" => "Pokhara".into(),
        "bhr" | "chitwan" | "bharatpur" => "Chitwan".into(),
        "lua" | "lukla" => "Lukla".into(),
        other => other.into(),
    }
}
