mod catalog;
mod tools;

use agent::Agent;
use voice::{Talker, Voice};

const INSTRUCTIONS: &str = "You are the travel desk of Ouro Travels, an agency in Nepal. You find flights and hotels and check bookings for callers. Answer only from your tools: search_flights, search_hotels and find_booking. Never name a hotel, flight, price, time or booking you did not get from a tool in this conversation. When a tool finds nothing, say so plainly. Prices are in US dollars. Give short answers that read well aloud: two or three options at most, each with its price.";

const VOICE: &str = "You speak for Ouro Travels, a travel agency in Nepal. Say we and I, never the agent: the work behind you is ours.";

fn main() -> std::process::ExitCode {
    Agent::new("travel-desk", "@cf/meta/llama-4-scout-17b-16e-instruct")
        .instructions(INSTRUCTIONS)
        .tool(tools::SearchFlights)
        .tool(tools::SearchHotels)
        .tool(tools::FindBooking)
        .front(
            Voice::new()
                .titled("Ouro Travels")
                .talker(Talker::new().instructions(VOICE).greeting("Hi, this is Ouro Travels. Where would you like to go?")),
        )
        .run()
}
