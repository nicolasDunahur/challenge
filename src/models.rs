use serde::{Serialize, Deserialize};
use rust_decimal::Decimal;

#[derive(Serialize, Deserialize, Clone)]
pub struct Client {
    pub id: u32,
    pub client_name: String,
    pub birth_date : String, 
    pub document_number: String,
    pub country: String,
    pub balance: Decimal,
}

#[derive(Deserialize)]
pub struct NewClientRequest {
    pub document_number: String,
    pub client_name: String,
    pub birth_date : String,
    pub country: String,
}

#[derive(Serialize)]
pub struct NewClientResponse {
    pub client_id: u32,
}

#[derive(Deserialize)]
pub struct CreditTransactionReq {
    pub client_id: u32,
    pub credit_amount: Decimal,
}

#[derive(Deserialize)]
pub struct DebitTransactionReq {
    pub client_id: u32,
    pub debit_amount: Decimal,
}

#[derive(Serialize)]
pub struct TransactionResponse {
    pub client_id: u32,
    pub new_balance: Decimal,
}

#[derive(Serialize)]
pub struct ApiError {
    pub error: &'static str,
    pub message: &'static str,
}