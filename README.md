

<p align="center">
  <img src="image.png" alt="BTC to USD" width="400"/>
</p>


## Project: BTC price fetcher

- A very simple **Iced** application that **calculates** the **real-time** price (BTC/USD) of an **arbitrary** amount of **Bitcoin**. It uses the Kraken API to fetch prices.

## Constraints
- BTC price may change tens of times (if not more) in a minute, and having the right price info in time is crucial in a trading application; only websockets gives us real time information. But, for our simple project this adds more complexity. We'll go with REST polling instead.

- The price we will fetch is the **last traded price**, because we don't know if the user is in a *ask* or *bid* position.

- It's a finance application, we surely don't want to let floating point types to mess up our calculations, we'll use the **rust_decimal** crate to better deal with decimal numbers.

## Project structure and choices
- I like to start Rust projects as combo of **lib** for the domain constructs and better testability, and a  **bin** that will contain the heavy deps and depend on the *lib*, but this project is small, a simple *bin* crate containing all the code is sufficient.

- We will use *String* values for the state for better UI integration, and parse from and to *Decimal* where it's appropriate.

## Crates used
  - **serde**, **serde_json** for data encoding/decoding.
  - **tokio** for async runtime/non-blocking setup.
  - **reqwest** for REST polling.
  - **thiserror** for error handling in our *lib*.
  - **chrono** for date/time manipulation.

## Implementation

- Used *VecDeque* for *price_snapshot* to get the queue effect and show the price snapshot in continue in the table. The problem is that we keep adding incming prices to the queue which can be a problem memory allocation wise with time. The solution is to use a bounded data structure like *BoundedVecDeque* and we only allocate a very specific number of possible price snapshots.

## How to run it?
`cargo run`
