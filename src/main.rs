use std::{collections::HashMap, time::Duration};

use iced::{
    Alignment::Center,
    Element,
    Length::{self, Fill},
    Subscription, Task, Theme,
    alignment::Horizontal::Left,
    application,
    time::every,
    widget::{column, container, text, text_input},
};

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub fn main() -> iced::Result {
    application(BtcPrice::new, BtcPrice::update, BtcPrice::view)
        .subscription(BtcPrice::subscription)
        .title(BtcPrice::title)
        .theme(BtcPrice::theme)
        .run()
}

pub struct BtcPrice {
    current_price: f64,
    amount: f64,
}

#[derive(Debug, Clone)]
enum Message {
    FetchPrice,
    PriceFetched(Result<f64, String>),
    AmountChanged(String),
    CalculatePrice,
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
                current_price: 1_f64,
                amount: 1_f64,
            },
            Task::perform(
                async { fetch_price().await.map_err(|e| e.to_string()) },
                Message::PriceFetched,
            ),
        )
    }

    fn result(&self) -> f64 {
        self.current_price * self.amount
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
                self.amount = amount.parse::<f64>().unwrap_or_default();
                Task::none()
            }
            Message::CalculatePrice => {
                self.result();
                Task::none()
            }
        }
    }

    fn view(&self) -> Element<Message> {
        let title = text("BTC/USD Calculator")
            .width(Fill)
            .size(40)
            .color([0.5, 0.5, 0.5])
            .align_x(Left);

        let amount_input = text_input("Enter BTC amount", self.amount.to_string().as_str())
            .id("new-task")
            .on_input(Message::AmountChanged)
            .on_submit(Message::CalculatePrice)
            .padding(15)
            .size(30)
            .align_x(Center);

        let price = text(self.result());

        let content = column![title, amount_input, price]
            .spacing(20)
            .max_width(800);

        container(container(content).width(Length::Fill).height(Length::Fill))
            .padding(20)
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .into()
    }

    fn subscription(&self) -> Subscription<Message> {
        let prices = every(Duration::from_secs(5)).map(|_| Message::FetchPrice);

        Subscription::batch(vec![prices])
    }

    fn theme(&self) -> Theme {
        Theme::Dark
    }
}

async fn fetch_price() -> Result<f64, FetchError> {
    let url = "https://api.kraken.com/0/public/Ticker?pair=XBTUSD".to_string();
    let resp: PriceResponse = reqwest::get(url).await?.json().await?;
    let price = resp.result["XXBTZUSD"].c[0]
        .parse::<f64>()
        .unwrap_or_default();

    Ok(price)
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
