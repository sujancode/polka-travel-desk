# Ouro Travels: a voice agent made with the Polka ADK

A travel desk you call. It finds flights and hotels in Nepal and checks bookings, and it answers from
its own records (`data/catalog.json`), not from what a model remembers.

[![Deploy on Polka](deploy.svg)](https://app.polkadots.sh/agents/new?from=https://github.com/sujancode/polka-travel-desk)

The button opens Polka with this repository filled in. Polka builds it and, because its front is a
voice, runs it on a host Polka keeps, one per version. Then call it from its page in the dashboard.

## What it is

- **The agent** (`src/main.rs`): a model with three tools and the instruction to answer only from them.
- **Its tools** (`src/tools.rs`): `search_flights`, `search_hotels` and `find_booking`, over the
  catalog in `data/catalog.json`.
- **Its voice**: the ADK's voice front. A fast voice agent talks with the caller while the agent
  works, and tells them what it found.

## Things to say

- "We want to fly from Kathmandu to Pokhara on the tenth of January, four of us."
- "Is there a hotel with a lake view and a family room?"
- "Is booking OT-1057 paid?" or "My bookings are under Maya Thapa."

The catalog is made up. Flights run on 10, 12 and 15 January 2027.

## Deploy from a terminal

```bash
polka login
polka deploy
```

`polka deploy` builds the program for Linux and saves a version that runs on a host Polka keeps.

## Tests

```bash
cargo test
```

The ADK (`sujancode/polka-adk`) is not public yet, so building this on your own machine needs access
to it. The button and `polka deploy` work without that.
