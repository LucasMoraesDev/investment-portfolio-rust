use serde::{Serialize, Deserialize};
use rust_decimal::Decimal;
use validator::Validate;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Validate)]
pub struct Asset {
    #[validate(length(min = 1, max = 10))]
    pub symbol: String,
    
    #[validate(length(min = 1, max = 100))]
    pub name: String,
    
    pub class: AssetClass,
    pub sector: Option<String>,
    pub currency: Currency,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, sqlx::Type)]
#[repr(i32)]
pub enum AssetClass {
    Stock = 1,
    Bond = 2,
    Crypto = 3,
    Commodity = 4,
    Cash = 5,
    RealEstate = 6,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Currency {
    BRL,
    USD,
    EUR,
}

impl Default for Currency {
    fn default() -> Self {
        Currency::BRL
    }
}

impl Asset {
    pub fn new(symbol: String, name: String, class: AssetClass) -> Self {
        Self {
            symbol,
            name,
            class,
            sector: None,
            currency: Currency::default(),
        }
    }
}

// Implementação para SQLx
impl sqlx::Type<sqlx::Sqlite> for AssetClass {
    fn type_info() -> <sqlx::Sqlite as sqlx::Database>::TypeInfo {
        <i32 as sqlx::Type<sqlx::Sqlite>>::type_info()
    }
}