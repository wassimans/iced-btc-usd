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

### Inputs/Outputs
- **Inputs**: BTC amount as text.
- **Outputs**: total BTC price as text, I'll show the best **bid** price for this project.

### Project structure
- I like to start Rust projects as combo of **lib** and **bin**:
  - the *lib* will contain the domain constructs (models, error handling etc), no heavy deps (Iced etc).
  - the *bin* is the actual Iced app, it contains the Iced and websocket deps and it calls the lib.
  
This structure gives me the ability to test the domain (lib) in a clean way, and the separation of concerns is setup from the start.

This project is small, a simple *bin* crate containing all the code is sufficient.

### User stories for MVP
- As a user I want to enter a BTC amount in order to get instant price for that amount in USD.

### Crates
- Given the requirements and constraints, it's clear that I need to add the following crates as deps to the project:
  - **serde**, **serde_json** for data encoding/decoding.
  - **tokio** for async runtime/non-blocking setup.
  - **reqwest** for REST polling.
  - **thiserror** for error handling in our *lib*.


