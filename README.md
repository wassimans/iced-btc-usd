# Project: BTC price fetcher

## Framing the project requirements
- Build an iced application that **calculates** the **real-time** price (BTC/USD) of an **arbitrary** amount of **Bitcoin**.

### Requirements
- Pull in price data from the **Kraken API**. The application should **update** the price from the API either through REST polling or via WebSockets.
- Use Kraken API for  pricing information.
- Keep value updated with fresh data from the API.

### Constraints
- BTC price may change tens of times (if not more) in a minute, and having the right price info in time is crucial in a trading application; only websockets gives us real time information. But, for our simple project this adds more complexity. We'll go with REST polling instead.

- The price we will fetch is the **last traded price**, because we don't know if the user is in a *ask* or *bid* position.

- It's a finance application, we surely don't want to let floating point types to mess up our calculations, we'll use the **rust_decimal** crate to better deal with decimal numbers.

### Inputs/Outputs
- **Inputs**: BTC amount as text.
- **Outputs**: total BTC price as text, I'll show the best **last traded price** price for this project.

### Project structure and choices
- I like to start Rust projects as combo of **lib** for the domain constructs and better testability, and a  **bin** that will contain the heavy deps and depend on the *lib*, but this project is small, a simple *bin* crate containing all the code is sufficient.

- We will use *String* values for the state for better UI integration, and parse from and to *Decimal* where it's appropriate.

### User stories for MVP
- As a user I want to enter a BTC amount in order to get instant price for that amount in USD.

### Crates
- Given the requirements and constraints, it's clear that we need to add at least the following crates as deps to the project:
  - **serde**, **serde_json** for data encoding/decoding.
  - **tokio** for async runtime/non-blocking setup.
  - **reqwest** for REST polling.
  - **thiserror** for error handling in our *lib*.
  - **chrono** for date/time manipulation.

## Implementation

- Basic user story: **implemented**.
- Used *VecDeque* for *price_snapshot* to get the queue effect and show the price snapshot in continue in the table. The problem is that we keep adding incming prices to the queue which can be a problem memory allocation wise with time. The solution is to use a bounded data structure like *BoundedVecDeque* and we only allocate a very specific number of possible price snapshots.

### Stretch goals

- Interesting visual design: I hope so.
- Replace the BTC amount input field with plain text when the user presses Enter. Click
the amount text to reinstate the input field: **implemented**.
- Store amount locally and restore on next load: **NOT** implemented, we could save the *current_price* in a json file and load it at stratup.
- Show the BTC/USD price alongside the calculated value: **implemented**.
- Add a "snapshot" button that appends date/time and BTC/USD price to a table: **NOT** implemented, we show it by default.
- Show price difference and change between snapshots: **implemented**.
- Store snapshots locally and restore on load: **NOT** implemented, same as the current_price, we can save the data to a json file an load it at startup.
- Buttons to dismiss individual snapshots: **NOT** implemented.
- Draw a chart with a Canvas with the history of received prices: **DID MY BEST**, was the most challenging part!

## How to run it?
`cargo run`
