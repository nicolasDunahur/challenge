use actix_web::{App, HttpServer, web};

mod handlers;
mod models;
mod state;
mod storage;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let app_state = web::Data::new(state::AppState::new());

    println!("Server starting on http://127.0.0.1:8080...");

    HttpServer::new(move || {
        App::new()
            .app_data(app_state.clone())
            .service(handlers::create_client)
            .service(handlers::credit_transaction)
            .service(handlers::debit_transaction)
            .service(handlers::get_balance)
            .service(handlers::store_balances)
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
