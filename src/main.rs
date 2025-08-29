use std::{
    collections::{HashMap, VecDeque},
    ops::Sub,
    time::Duration,
};

use chrono::Local;
use iced::{
    Alignment::Center,
    Element,
    Length::{self, Fill, FillPortion},
    Subscription, Task, Theme,
    alignment::Horizontal::{Left, Right},
    application, color,
    time::every,
    widget::{Text, column, container, mouse_area, row, text, text_input},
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

struct BtcPrice {
    current_price: String,
    previous_price: String,
    amount: String,
    input_disabled: bool,
    price_snapshot: VecDeque<PriceSnapshot>,
}

#[derive(Debug, Clone, Default)]
enum PriceColor {
    Red,
    Green,
    #[default]
    Neutral,
}

#[derive(Debug, Clone)]
enum Message {
    FetchPrice,
    PriceFetched(Result<String, String>),
    AmountChanged(String),
    CalculatePrice(bool),
}

#[derive(Debug, Error)]
enum FetchError {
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
                previous_price: "1".to_owned(),
                amount: "1".to_owned(),
                input_disabled: false,
                price_snapshot: VecDeque::with_capacity(5),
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
            Message::PriceFetched(Ok(new_price)) => {
                self.previous_price = if self.current_price != "1".to_owned() {
                    self.current_price.clone()
                } else {
                    new_price.clone()
                };
                self.current_price = new_price.clone();
                let previous_price_decimal = parse_decimal(&self.previous_price);
                let new_price_decimal = parse_decimal(&self.current_price);
                let change = new_price_decimal - previous_price_decimal;
                let mut color = PriceColor::Neutral;
                if change > Decimal::from(0) {
                    color = PriceColor::Green;
                } else if change < Decimal::from(0) {
                    color = PriceColor::Red;
                } else {
                    color = PriceColor::Neutral;
                }

                self.price_snapshot.push_front(PriceSnapshot {
                    date: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
                    price: parse_string(&new_price),
                    change: parse_string(&change.to_string()),
                    change_color: color,
                });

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
                .align_x(Left),
        )
        .on_press(Message::CalculatePrice(!self.input_disabled));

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

        let snapshot_header: row::Row<'_, _, _, _> = row![
            text("Date").size(20).width(FillPortion(2)),
            text("Price").size(20).width(FillPortion(1)),
            text("Change").size(20).width(FillPortion(1)),
        ]
        .spacing(20);

        let snapshot_rows = self.price_snapshot.iter().take(7).map(
            |PriceSnapshot {
                 date,
                 price,
                 change,
                 change_color,
             }| {
                Element::from(
                    row![
                        text(date).width(FillPortion(2)),
                        text(price).width(FillPortion(1)),
                        text(change)
                            .color(color!(color_matcher(change_color)))
                            .width(FillPortion(1)),
                    ]
                    .spacing(5),
                )
            },
        );

        let snapshot_table = column![snapshot_header].extend(snapshot_rows).spacing(5);

        let content = column![
            btc_amount,
            calculated_price,
            amount_input,
            current_price,
            snapshot_table
        ]
        .spacing(20)
        .max_width(800);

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

fn color_matcher(price_color: &PriceColor) -> u32 {
    match price_color {
        PriceColor::Red => u32::from_str_radix(&"0xed230d"[2..], 16).unwrap(),
        PriceColor::Green => u32::from_str_radix(&"0x3aab6c"[2..], 16).unwrap(),
        PriceColor::Neutral => u32::from_str_radix(&"0xe3e5ea"[2..], 16).unwrap(),
    }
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

#[derive(Debug, Default)]
struct PriceSnapshot {
    date: String,
    price: String,
    change: String,
    change_color: PriceColor,
}
