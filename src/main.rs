use std::{collections::HashMap, time::Duration};

use iced::{
    alignment::Horizontal::{Left, Right}, application, color, time::every, widget::{column, container, mouse_area, text, text_input, Text}, Element, Length::{self, Fill}, Renderer, Subscription, Task, Theme
};

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use thiserror::Error;

pub fn main() -> iced::Result {
    application(BtcPrice::new, BtcPrice::update, BtcPrice::view)
        .subscription(BtcPrice::subscription)
        .title(BtcPrice::title)
        .window_size((500.0, 800.0))
        .theme(BtcPrice::theme)
        .run()
}

pub struct BtcPrice {
    current_price: String,
    amount: String,
    input_disabled: bool,
}

#[derive(Debug, Clone)]
enum Message {
    FetchPrice,
    PriceFetched(Result<String, String>),
    AmountChanged(String),
    CalculatePrice(bool),
}

#[derive(Debug, Error)]
pub enum FetchError {
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),

    #[error("Failed to parse JSON: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Price field missing in response")]
    MissingField,

    #[error("Failed to parse price string: {0}")]
    Parse(#[from] std::num::ParseFloatError),
}

impl BtcPrice {
    fn new() -> (Self, Task<Message>) {
        (
            Self {
                current_price: "1".to_owned(),
                amount: "1".to_owned(),
                input_disabled: false,
            },
            Task::perform(
                async { fetch_price().await.map_err(|e| e.to_string()) },
                Message::PriceFetched,
            ),
        )
    }

    fn result(&self) -> Decimal {
        parse_decimal(&self.current_price) * parse_decimal(&self.amount)
    }

    fn title(&self) -> String {
        "BTC/USD Calculator".into()
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::FetchPrice => Task::perform(
                async { fetch_price().await.map_err(|e| e.to_string()) },
                Message::PriceFetched,
            ),
            Message::PriceFetched(Ok(current_price)) => {
                self.current_price = current_price;
                Task::none()
            }
            Message::PriceFetched(Err(e)) => {
                eprintln!("{e}");
                Task::none()
            }
            Message::AmountChanged(amount) => {
                self.amount = amount;
                Task::none()
            }
            Message::CalculatePrice(disabled) => {
                self.input_disabled = disabled;
                self.result();
                Task::none()
            }
        }
    }

    fn view(&self) -> Element<Message> {
        let btc_txt = format!("₿{}", parse_string(&self.amount));
        let current_price = format!("Current price: {}", parse_string(&self.current_price));
        let price_result = format!("${}", parse_string(self.result().to_string().as_str()));

        let btc_amount = mouse_area(
            text(btc_txt)
            .width(Fill)
            .size(60)
            .color(color!(0xe3e6eb))
            .align_x(Left)
        ).on_press(Message::CalculatePrice(!self.input_disabled));

        let calculated_price = text(price_result)
            .width(Fill)
            .size(30)
            .color(color!(0x41bc74))
            .align_x(Left);

        let amount_input = match self.input_disabled {
            true => text_input("Enter BTC amount", &self.amount)
                .on_submit(Message::CalculatePrice(!self.input_disabled))
                .padding(10)
                .size(25)
                .align_x(Left),
            false => text_input("Enter BTC amount", &self.amount)
                .on_input(Message::AmountChanged)
                .on_submit(Message::CalculatePrice(!self.input_disabled))
                .padding(10)
                .size(25)
                .align_x(Left),
        };

        let current_price = text(current_price)
            .width(Fill)
            .size(17)
            .color(color!(0xa6b0bf))
            .align_x(Right);

        let content = column![
            btc_amount,
            calculated_price,
            amount_input,
            current_price
        ].spacing(20).max_width(800);

        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(20)
            .center_x(Length::Fill)
            .center_y(Length::Shrink)
            .into()
    }

    fn subscription(&self) -> Subscription<Message> {
        let prices = every(Duration::from_secs(5)).map(|_| Message::FetchPrice);

        Subscription::batch(vec![prices])
    }

    fn theme(&self) -> Theme {
        Theme::Nightfly
    }
}

async fn fetch_price() -> Result<String, FetchError> {
    let url = "https://api.kraken.com/0/public/Ticker?pair=XBTUSD".to_string();
    let resp: PriceResponse = reqwest::get(url).await?.json().await?;
    let price = &resp.result["XXBTZUSD"].c[0];

    Ok(price.to_owned())
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
struct BtcTicker {
    c: Vec<String>,
}

#[derive(Deserialize)]
#[allow(dead_code)]
struct PriceResponse {
    error: Vec<String>,
    result: HashMap<String, BtcTicker>,
}

fn parse_decimal(input: &str) -> Decimal {
    let clean = input.replace(",", ".");
    clean.parse::<Decimal>().unwrap_or_default()
}

fn parse_string(input: &str) -> String {
    let mut formatted: String = String::new();
    if let Ok(num) = input.replace(",", ".").parse::<Decimal>() {
        formatted = format!("{:.2}", num);
    }

    formatted
}
