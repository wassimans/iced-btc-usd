# Project: BTC price fetcher

## Framing the project requirements
- Build an iced application that **calculates** the **real-time** price (BTC/USD) of an **arbitrary** amount of **Bitcoin**.

### Requirements
- Pull in price data from the **Kraken API**. The application should **update** the price from the API
either through REST polling or via WebSockets.
- Use Kraken API for  pricing information.
- Keep value updated with fresh data from the API.

### Constraints
- BTC price may change tens of times (if not more) in a minute, and having the right price info in time is crucial in a trading application; only websockets gives us real time information. But, for our simple project this adds more complexity. I'll go with REST polling instead.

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


