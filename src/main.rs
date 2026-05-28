use rust_decimal_macros::dec;
use investment_portfolio::{Portfolio, Asset, AssetClass};
use std::collections::HashMap;

fn main() {
    println!("=== 📊 SISTEMA DE CARTEIRA DE INVESTIMENTOS ===\n");
    
    // Criar carteira
    let mut portfolio = Portfolio::new();
    portfolio.add_cash(dec!(50000)); // Aumentei para R$ 50.000
    println!("💰 Saldo inicial: R$ {:.2}", portfolio.cash_balance);
    
    // Criar ativos
    let asset1 = Asset::new(
        "AAPL".to_string(),
        "Apple Inc.".to_string(),
        AssetClass::Stock,
    );
    
    let asset2 = Asset::new(
        "BTC".to_string(),
        "Bitcoin".to_string(),
        AssetClass::Crypto,
    );
    
    // Comprar ações
    println!("\n📈 Comprando ações...");
    match portfolio.add_holding(asset1, dec!(10), dec!(150.50)) {
        Ok(_) => println!("✅ Comprou 10 AAPL a R$ 150.50"),
        Err(e) => println!("❌ Erro: {}", e),
    }
    
    // Comprar crypto (agora com saldo suficiente)
    println!("\n📈 Comprando crypto...");
    match portfolio.add_holding(asset2, dec!(0.5), dec!(25000.00)) {
        Ok(_) => println!("✅ Comprou 0.5 BTC a R$ 25.000"),
        Err(e) => println!("❌ Erro: {}", e),
    }
    
    // Preços atuais
    let mut current_prices = HashMap::new();
    current_prices.insert("AAPL".to_string(), dec!(175.30));
    current_prices.insert("BTC".to_string(), dec!(32000.00));
    
    // Resumo da carteira
    let summary = portfolio.get_summary(&current_prices);
    
    println!("\n=== 📊 RESUMO DA CARTEIRA ===");
    println!("💵 Valor total: R$ {:.2}", summary.total_value);
    println!("💰 Saldo em caixa: R$ {:.2}", summary.cash_balance);
    println!("📦 Número de ativos: {}", summary.number_of_holdings);
    
    println!("\n=== 📈 CONCENTRAÇÃO ===");
    for (symbol, percent) in &summary.concentration {
        println!("{}: {:.1}%", symbol, percent * 100.0);
    }
    
    println!("\n=== 🎯 ALOCAÇÃO POR CLASSE ===");
    for (class, percent) in &summary.allocation_by_class {
        println!("{}: {:.1}%", class, percent * 100.0);
    }
    
    // Verificar necessidade de rebalanceamento
    println!("\n=== ⚖️ ANÁLISE DE REBALANCEAMENTO ===");
    let deviations = portfolio.needs_rebalancing(&current_prices, 0.05);
    if deviations.is_empty() {
        println!("✅ Carteira dentro da alocação alvo (±5%)");
    } else {
        println!("⚠️ Necessita rebalanceamento:");
        for deviation in deviations {
            println!("  • {}", deviation);
        }
    }
    
    println!("\n✅ Sistema funcionando perfeitamente!");
}