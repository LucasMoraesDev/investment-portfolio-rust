use serde::{Serialize, Deserialize};
use rust_decimal::Decimal;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AssetClass {
    Stock,
    Bond,
    Crypto,
    Commodity,
    Cash,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Asset {
    pub symbol: String,
    pub name: String,
    pub class: AssetClass,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Holding {
    pub asset: Asset,
    pub quantity: Decimal,
    pub avg_price: Decimal,
}

impl Asset {
    pub fn new(symbol: String, name: String, class: AssetClass) -> Self {
        Self { symbol, name, class }
    }
}