use futures_util::future::BoxFuture;
use harness::{Outcome, Tool};
use serde_json::{json, Value};

use crate::catalog::{catalog, city_of, same};

pub struct SearchFlights;
pub struct SearchHotels;
pub struct FindBooking;

fn text(arguments: &Value, name: &str) -> Option<String> {
    arguments[name].as_str().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string)
}

fn answered(found: Vec<Value>, none: &str) -> Outcome {
    if found.is_empty() {
        Outcome::ok(none)
    } else {
        Outcome::ok(json!(found).to_string())
    }
}

impl Tool for SearchFlights {
    fn spec(&self) -> gateway::Tool {
        gateway::Tool::new(
            "search_flights",
            "Flights between two cities in Nepal on a date, with their times, prices per person in USD and seats left.",
            json!({
                "type": "object",
                "properties": {
                    "from": { "type": "string", "description": "The city flown from, such as Kathmandu" },
                    "to": { "type": "string", "description": "The city flown to, such as Pokhara" },
                    "date": { "type": "string", "description": "The day, as YYYY-MM-DD" },
                    "passengers": { "type": "integer", "description": "How many people fly" }
                },
                "required": ["from", "to", "date"]
            }),
        )
    }

    fn call(&self, arguments: Value) -> BoxFuture<'_, Outcome> {
        Box::pin(async move {
            let (Some(from), Some(to), Some(date)) = (text(&arguments, "from"), text(&arguments, "to"), text(&arguments, "date")) else {
                return Outcome::error("search_flights needs from, to and date (YYYY-MM-DD).");
            };
            let passengers = arguments["passengers"].as_u64().unwrap_or(1) as u32;
            let (from, to) = (city_of(&from), city_of(&to));
            let found = catalog()
                .flights
                .iter()
                .filter(|f| same(&f.from, &from) && same(&f.to, &to) && f.date == date)
                .map(|f| {
                    let mut flight = json!(f);
                    flight["enough_seats"] = json!(f.seats_left >= passengers);
                    flight["total_usd"] = json!(f.price_usd * passengers);
                    flight
                })
                .collect();
            answered(found, &format!("No flights from {from} to {to} on {date}."))
        })
    }

    fn read_only(&self) -> bool {
        true
    }

    fn parallel(&self) -> bool {
        true
    }
}

impl Tool for SearchHotels {
    fn spec(&self) -> gateway::Tool {
        gateway::Tool::new(
            "search_hotels",
            "Hotels in a city in Nepal, with their price per night in USD, rating, whether they look onto the lake and whether they have family rooms.",
            json!({
                "type": "object",
                "properties": {
                    "city": { "type": "string", "description": "The city, such as Pokhara" },
                    "lake_view": { "type": "boolean", "description": "Only hotels with a view of the lake" },
                    "family_room": { "type": "boolean", "description": "Only hotels with a room for a family" },
                    "most_per_night_usd": { "type": "integer", "description": "The most a night may cost" }
                },
                "required": ["city"]
            }),
        )
    }

    fn call(&self, arguments: Value) -> BoxFuture<'_, Outcome> {
        Box::pin(async move {
            let Some(city) = text(&arguments, "city") else {
                return Outcome::error("search_hotels needs a city.");
            };
            let city = city_of(&city);
            let lake = arguments["lake_view"].as_bool() == Some(true);
            let family = arguments["family_room"].as_bool() == Some(true);
            let most = arguments["most_per_night_usd"].as_u64().map(|n| n as u32);
            let found = catalog()
                .hotels
                .iter()
                .filter(|h| same(&h.city, &city) && (!lake || h.lake_view) && (!family || h.family_rooms) && most.is_none_or(|m| h.price_per_night_usd <= m))
                .map(|h| json!(h))
                .collect();
            answered(found, &format!("No hotels in {city} match that."))
        })
    }

    fn read_only(&self) -> bool {
        true
    }

    fn parallel(&self) -> bool {
        true
    }
}

impl Tool for FindBooking {
    fn spec(&self) -> gateway::Tool {
        gateway::Tool::new(
            "find_booking",
            "A caller's bookings with Ouro Travels, by reference (OT-1042) or by the name they were made in: the trip, its date, its total and whether it is paid.",
            json!({
                "type": "object",
                "properties": {
                    "reference": { "type": "string", "description": "The booking's reference, such as OT-1042" },
                    "name": { "type": "string", "description": "The full name the booking was made in" }
                }
            }),
        )
    }

    fn call(&self, arguments: Value) -> BoxFuture<'_, Outcome> {
        Box::pin(async move {
            let reference = text(&arguments, "reference");
            let name = text(&arguments, "name");
            if reference.is_none() && name.is_none() {
                return Outcome::error("Ask the caller for their booking reference or the name it was made in.");
            }
            let found = catalog()
                .bookings
                .iter()
                .filter(|b| reference.as_deref().is_some_and(|r| same(&b.reference, r)) || name.as_deref().is_some_and(|n| same(&b.name, n)))
                .map(|b| json!(b))
                .collect();
            answered(found, "No booking under that reference or name.")
        })
    }

    fn read_only(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(tool: &dyn Tool, arguments: Value) -> Outcome {
        futures_executor::block_on(tool.call(arguments))
    }

    #[test]
    fn flights_are_found_by_city_names_callers_say_and_say_whether_a_family_fits() {
        let found = run(&SearchFlights, json!({ "from": "kathmandu", "to": "Pokaro", "date": "2027-01-10", "passengers": 4 }));
        let flights: Vec<Value> = serde_json::from_str(&found.content).unwrap();
        assert_eq!(flights.len(), 3);
        assert_eq!(flights[0]["total_usd"], 448);
        assert_eq!(flights[1]["enough_seats"], true);
        assert_eq!(flights[2]["enough_seats"], false);
        assert!(run(&SearchFlights, json!({ "from": "Pokhara", "to": "Lukla", "date": "2027-01-10" })).content.starts_with("No flights"));
        assert!(run(&SearchFlights, json!({ "from": "Pokhara" })).is_error);
    }

    #[test]
    fn hotels_with_a_lake_view_and_a_family_room_are_only_those() {
        let found = run(&SearchHotels, json!({ "city": "Pokhara", "lake_view": true, "family_room": true }));
        let hotels: Vec<Value> = serde_json::from_str(&found.content).unwrap();
        let names: Vec<&str> = hotels.iter().map(|h| h["name"].as_str().unwrap()).collect();
        assert_eq!(names, ["Phewa Shore Retreat", "Sarangkot Ridge Lodge"]);
        assert!(run(&SearchHotels, json!({ "city": "Pokhara", "most_per_night_usd": 30 })).content.starts_with("No hotels"));
    }

    #[test]
    fn a_booking_is_found_by_reference_or_name_and_nothing_without_either() {
        let by_name: Vec<Value> = serde_json::from_str(&run(&FindBooking, json!({ "name": "maya thapa" })).content).unwrap();
        assert_eq!(by_name.len(), 2);
        let by_reference: Vec<Value> = serde_json::from_str(&run(&FindBooking, json!({ "reference": "ot-1057" })).content).unwrap();
        assert_eq!(by_reference[0]["paid"], false);
        assert!(run(&FindBooking, json!({})).is_error);
    }
}
