use std::collections::HashMap;
use rust_decimal::Decimal;
use rust_decimal::prelude::ToPrimitive;
use serde::{Serialize, Deserialize};
use crate::models::{Asset, AssetClass, Holding};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Portfolio {
    holdings: HashMap<String, Holding>,
    pub cash_balance: Decimal,
    target_allocation: HashMap<AssetClass, f64>,
}

#[derive(Debug, Serialize)]
pub struct PortfolioSummary {
    pub total_value: Decimal,
    pub cash_balance: Decimal,
    pub number_of_holdings: usize,
    pub concentration: HashMap<String, f64>,
    pub allocation_by_class: HashMap<String, f64>,
}

impl Portfolio {
    pub fn new() -> Self {
        let mut target_allocation = HashMap::new();
        target_allocation.insert(AssetClass::Stock, 0.50);
        target_allocation.insert(AssetClass::Bond, 0.30);
        target_allocation.insert(AssetClass::Cash, 0.20);
        
        Self {
            holdings: HashMap::new(),
            cash_balance: Decimal::new(0, 1),
            target_allocation,
        }
    }

    pub fn add_cash(&mut self, amount: Decimal) {
        self.cash_balance += amount;
    }

    pub fn remove_cash(&mut self, amount: Decimal) -> Result<(), String> {
        if amount > self.cash_balance {
            return Err(format!("Saldo insuficiente: disponível R${}", self.cash_balance));
        }
        self.cash_balance -= amount;
        Ok(())
    }

    pub fn add_holding(&mut self, asset: Asset, quantity: Decimal, price: Decimal) -> Result<(), String> {
        let cost = quantity * price;
        self.remove_cash(cost)?;
        
        let entry = self.holdings.entry(asset.symbol.clone()).or_insert(Holding {
            asset,
            quantity: Decimal::new(0, 1),
            avg_price: Decimal::new(0, 1),
        });
        
        let new_quantity = entry.quantity + quantity;
        let total_cost = (entry.quantity * entry.avg_price) + cost;
        entry.avg_price = total_cost / new_quantity;
        entry.quantity = new_quantity;
        
        Ok(())
    }

    pub fn remove_holding(&mut self, symbol: &str, quantity: Decimal, price: Decimal) -> Result<(), String> {
        let entry = self.holdings.get_mut(symbol).ok_or_else(|| format!("Ativo {} não encontrado", symbol))?;
        
        if quantity > entry.quantity {
            return Err("Quantidade insuficiente para venda".to_string());
        }
        
        let proceeds = quantity * price;
        self.cash_balance += proceeds;
        entry.quantity -= quantity;
        
        if entry.quantity == Decimal::new(0, 1) {
            self.holdings.remove(symbol);
        }
        
        Ok(())
    }

    pub fn get_current_value(&self, prices: &HashMap<String, Decimal>) -> Decimal {
        let holdings_value: Decimal = self.holdings
            .iter()
            .filter_map(|(symbol, holding)| {
                prices.get(symbol).map(|price| holding.quantity * price)
            })
            .sum();
        
        holdings_value + self.cash_balance
    }

    pub fn get_allocation_by_class(&self, prices: &HashMap<String, Decimal>) -> HashMap<AssetClass, Decimal> {
        let mut allocation = HashMap::new();
        
        for holding in self.holdings.values() {
            if let Some(price) = prices.get(&holding.asset.symbol) {
                let value = holding.quantity * price;
                *allocation.entry(holding.asset.class.clone()).or_insert(Decimal::new(0, 1)) += value;
            }
        }
        
        *allocation.entry(AssetClass::Cash).or_insert(Decimal::new(0, 1)) += self.cash_balance;
        allocation
    }

    pub fn needs_rebalancing(&self, prices: &HashMap<String, Decimal>, tolerance: f64) -> Vec<String> {
    let current_allocation = self.get_allocation_by_class(prices);
    let total = self.get_current_value(prices);
    
    let mut deviations = Vec::new();
    
    for (class, &target) in &self.target_allocation {
        // Corrigido: criar uma variável temporária para o valor padrão
        let default_zero = Decimal::new(0, 1);
        let current_value = current_allocation.get(class).unwrap_or(&default_zero);
        let current_percent = if total != Decimal::new(0, 1) {
            (*current_value / total).to_f64().unwrap_or(0.0)
        } else {
            0.0
        };
        
        let deviation = (current_percent - target).abs();
        if deviation > tolerance {
            deviations.push(format!(
                "{:?}: {:.1}% (alvo {:.1}%)",
                class, current_percent * 100.0, target * 100.0
            ));
        }
    }
    
    deviations
}

    pub fn get_summary(&self, prices: &HashMap<String, Decimal>) -> PortfolioSummary {
        let total_value = self.get_current_value(prices);
        
        let concentration: HashMap<String, f64> = self.holdings
            .iter()
            .filter_map(|(symbol, holding)| {
                prices.get(symbol).map(|price| {
                    let value = holding.quantity * price;
                    let percentage = if total_value != Decimal::new(0, 1) {
                        (value / total_value).to_f64().unwrap_or(0.0)
                    } else {
                        0.0
                    };
                    (symbol.clone(), percentage)
                })
            })
            .collect();
        
        let allocation_by_class: HashMap<String, f64> = self
            .get_allocation_by_class(prices)
            .into_iter()
            .map(|(class, value)| {
                let percentage = if total_value != Decimal::new(0, 1) {
                    (value / total_value).to_f64().unwrap_or(0.0)
                } else {
                    0.0
                };
                (format!("{:?}", class), percentage)
            })
            .collect();
        
        PortfolioSummary {
            total_value,
            cash_balance: self.cash_balance,
            number_of_holdings: self.holdings.len(),
            concentration,
            allocation_by_class,
        }
    }
}

impl Default for Portfolio {
    fn default() -> Self {
        Self::new()
    }
}