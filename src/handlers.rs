use actix_web::{get, post, web, HttpResponse, Responder};
use rand::Rng;
use rust_decimal::Decimal;
use crate::state::AppState;
use crate::storage;
use crate::models::{
    Client, NewClientRequest, NewClientResponse, 
    CreditTransactionReq, DebitTransactionReq, TransactionResponse, ApiError
};
use chrono::Local;

#[post("/new_client")]
pub async fn create_client(
    state: web::Data<AppState>, 
    req: web::Json<NewClientRequest>
) -> impl Responder {
    let mut map = state.clients.write().await;

    if req.document_number.trim().is_empty() {
        return HttpResponse::BadRequest().json(ApiError {
            error: "EMPTY_DOCUMENT",
            message: "Document number cannot be empty or whitespace.",
        });
    }

    let doc_exists = map.values().any(|c| c.document_number == req.document_number);
    if doc_exists {
        return HttpResponse::BadRequest().json(ApiError {
            error: "DUPLICATE_DOCUMENT",
            message: "A client with the same document number already exists."
        });
    }
    let new_id: u32 = loop {
        let candidate_id = rand::thread_rng().gen_range(1000..100000);
        if !map.contains_key(&candidate_id) {
            break candidate_id;
        }
    };

    let new_client = Client {
        id: new_id,
        client_name: req.client_name.clone(),
        balance: Decimal::ZERO,
        birth_date: req.birth_date.clone(),
        document_number: req.document_number.clone(),
        country: req.country.clone()
    };

    map.insert(new_id, new_client);

    HttpResponse::Ok().json(NewClientResponse { client_id: new_id })
}

#[post("/new_credit_transaction")]
pub async fn credit_transaction(
    state: web::Data<AppState>,
    req: web::Json<CreditTransactionReq>
) -> impl Responder {
    if req.credit_amount <= Decimal::ZERO {
    return HttpResponse::BadRequest().json(ApiError {
        error: "INVALID_AMOUNT",
        message: "Transaction amount must be greater than zero.",
    });
}
    let mut map = state.clients.write().await;

    if let Some(client) = map.get_mut(&req.client_id) {
        client.balance += req.credit_amount;

        HttpResponse::Ok().json(TransactionResponse {
            client_id: client.id,
            new_balance: client.balance,
        })
    } else {
        HttpResponse::NotFound().json(ApiError {
            error: "CLIENT_NOT_FOUND",
            message: "The specified client was not found."
        })
    }
}

#[post("/new_debit_transaction")]
pub async fn debit_transaction(
    state: web::Data<AppState>,
    req: web::Json<DebitTransactionReq>
) -> impl Responder {
    if req.debit_amount <= Decimal::ZERO {
        return HttpResponse::BadRequest().json(ApiError {
            error: "INVALID_AMOUNT",
            message: "Transaction amount must be greater than zero.",
        });
    }
    let mut map = state.clients.write().await;

    if let Some(client) = map.get_mut(&req.client_id) {
        if client.balance >= req.debit_amount {
            client.balance -= req.debit_amount;

            HttpResponse::Ok().json(TransactionResponse {
                client_id: client.id,
                new_balance: client.balance,
            })
        } else {
            HttpResponse::BadRequest().json(ApiError {
                error: "INSUFFICIENT_FUNDS",
                message: "The client does not have enough balance for this debit transaction."
            })
        }
    } else {
        HttpResponse::NotFound().json(ApiError {
            error: "CLIENT_NOT_FOUND",
            message: "The specified client was not found."
        })
    }
}

#[get("/client_balance/{user_id}")]
pub async fn get_balance(
    state: web::Data<AppState>,
    path: web::Path<u32>
) -> impl Responder {
    let id = path.into_inner();
    let map = state.clients.read().await;

    if let Some(client) = map.get(&id) {
        HttpResponse::Ok().json(client.clone())
    } else {
        HttpResponse::NotFound().json(ApiError {
            error: "CLIENT_NOT_FOUND",
            message: "The specified client was not found."
        })
    }
}

#[post("/store_balances")]
pub async fn store_balances(state: web::Data<AppState>) -> impl Responder {
    let current_date = Local::now().format("%d%m%Y").to_string();

    let result = web::block(move || {
        storage::store_balances(&state, &current_date)
    }).await;

    let file_name = match result {
        Ok(Ok(name)) => name,
        _ => {
            eprintln!("Error storing balances");
            return HttpResponse::InternalServerError().json(ApiError {
                error: "SERVER_ERROR",
                message: "Internal server error"
            });
        }
    };

    HttpResponse::Ok().json(format!("Balances stored in file: {}", file_name))
}