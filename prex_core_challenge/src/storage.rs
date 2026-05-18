use std::fs::File;
use std::io::{Write, Result};
use crate::state::AppState;
use rust_decimal::Decimal;

pub fn store_balances(
    state: &AppState,
    date_str: &str,
) -> Result<String> {
    let mut clients = state.clients.blocking_write();
    let file_number = *state.file_counter.blocking_read();
    let file_name = format!("output/{}_{}.DAT", date_str, file_number);
    let _ = std::fs::create_dir("output");
    let mut file = File::create(&file_name)?;

for (id, client) in clients.iter_mut() {
        let line = format!("{} {}\n", id, client.balance);
        file.write_all(line.as_bytes())?;
        client.balance = Decimal::ZERO;
    }

    *(state.file_counter.blocking_write()) += 1;

    Ok(file_name)
}