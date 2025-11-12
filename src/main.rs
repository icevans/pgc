use anyhow::Result;
use pgc::PgClient;

fn main() -> Result<(), anyhow::Error> {
    let mut pgc = PgClient::new("localhost", 5432, "postgres", "postgres").connect()?;

    let (_, date_rows) = pgc.simple_query("SELECT current_date")?;

    println!("We selected the date: {}", date_rows[0][0]);

    Ok(())
}
