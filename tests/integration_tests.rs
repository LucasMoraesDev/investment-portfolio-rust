#[cfg(test)]
mod tests {
    use investment_portfolio::{Portfolio, Asset, AssetClass};
    use rust_decimal_macros::dec;
    use std::collections::HashMap;

    #[test]
    fn test_create_portfolio() {
        let portfolio = Portfolio::new();
        assert_eq!(portfolio.cash_balance, dec!(0));
        assert_eq!(portfolio.get_current_value(&HashMap::new()), dec!(0));
    }

    #[test]
    fn test_add_cash() {
        let mut portfolio = Portfolio::new();
        portfolio.add_cash(dec!(1000));
        assert_eq!(portfolio.cash_balance, dec!(1000));
    }

    #[test]
    fn test_buy_asset() {
        let mut portfolio = Portfolio::new();
        portfolio.add_cash(dec!(5000));
        
        let asset = Asset::new(
            "PETR4".to_string(),
            "Petrobras".to_string(),
            AssetClass::Stock,
        );
        
        portfolio.add_holding(asset, dec!(100), dec!(25.50)).unwrap();
        assert_eq!(portfolio.cash_balance, dec!(2450));
    }

    #[test]
    fn test_insufficient_funds() {
        let mut portfolio = Portfolio::new();
        portfolio.add_cash(dec!(100));
        
        let asset = Asset::new(
            "VALE3".to_string(),
            "Vale".to_string(),
            AssetClass::Stock,
        );
        
        let result = portfolio.add_holding(asset, dec!(10), dec!(50.00));
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Saldo insuficiente"));
    }

    #[test]
    fn test_sell_asset() {
        let mut portfolio = Portfolio::new();
        portfolio.add_cash(dec!(5000));
        
        let asset = Asset::new(
            "ITUB4".to_string(),
            "Itaú".to_string(),
            AssetClass::Stock,
        );
        
        portfolio.add_holding(asset, dec!(100), dec!(30.00)).unwrap();
        portfolio.remove_holding("ITUB4", dec!(50), dec!(35.00)).unwrap();
        
        assert_eq!(portfolio.cash_balance, dec!(3750)); // 2000 + 1750
    }

    #[test]
    fn test_portfolio_value() {
        let mut portfolio = Portfolio::new();
        portfolio.add_cash(dec!(1000));
        
        let asset = Asset::new(
            "AAPL".to_string(),
            "Apple".to_string(),
            AssetClass::Stock,
        );
        
        portfolio.add_holding(asset, dec!(10), dec!(150.00)).unwrap();
        
        let mut prices = HashMap::new();
        prices.insert("AAPL".to_string(), dec!(180.00));
        
        assert_eq!(portfolio.get_current_value(&prices), dec!(2800)); // 1800 + 1000
    }
}