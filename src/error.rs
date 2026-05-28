use thiserror::Error;

#[derive(Error, Debug)]
pub enum PortfolioError {
    #[error("Erro de validação: {0}")]
    ValidationError(String),
    
    #[error("Saldo insuficiente: disponível {available}, necessário {required}")]
    InsufficientFunds { available: String, required: String },
    
    #[error("Ativo não encontrado: {0}")]
    AssetNotFound(String),
    
    #[error("Erro de banco de dados: {0}")]
    DatabaseError(#[from] sqlx::Error),
    
    #[error("Erro de API externa: {0}")]
    ApiError(String),
    
    #[error("Erro de serialização: {0}")]
    SerializationError(#[from] serde_json::Error),
}

impl From<rust_decimal::Error> for PortfolioError {
    fn from(err: rust_decimal::Error) -> Self {
        PortfolioError::ValidationError(err.to_string())
    }
}