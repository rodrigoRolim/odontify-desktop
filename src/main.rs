use rusqlite::Connection;

// initialize DB -> open or create and open odontify -> Create Patients table if necessary -> return Ok
fn initialize_database() -> Result<Connection, rusqlite::Error> {
    let connection = Connection::open("odontify.db")?;

    connection.execute(
        "CREATE TABLE IF NOT EXISTS patients (
            id INTEGER PRIMARY KEY,
            name TEXT NOT NULL,
            age INTEGER NOT NULL
        )",
        [],
    )?;

    Ok(connection)
}

fn main() {
    match initialize_database() {
        Ok(_connection) => println!("Databse initialized"),
        Err(error) => println!("Database error> {error}"),
    }
}
