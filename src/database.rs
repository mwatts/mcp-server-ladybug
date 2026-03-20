use std::fmt::Write;

use comfy_table::{presets::ASCII_FULL, Table};
use tracing::info;

use crate::error::LadybugError;

pub struct DatabaseClient {
    db: lbug::Database,
    max_rows: usize,
    max_chars: usize,
}

impl DatabaseClient {
    pub fn new(db_path: &str, max_rows: usize, max_chars: usize) -> Result<Self, LadybugError> {
        info!("Connecting to Ladybug database at: {db_path}");

        let db = lbug::Database::new(db_path, lbug::SystemConfig::default())
            .map_err(|e| LadybugError::Database(e.to_string()))?;

        let client = Self {
            db,
            max_rows,
            max_chars,
        };

        // Load extensions using a temporary connection
        client.load_extensions()?;

        Ok(client)
    }

    fn load_extensions(&self) -> Result<(), LadybugError> {
        let conn = lbug::Connection::new(&self.db)
            .map_err(|e| LadybugError::Database(e.to_string()))?;

        info!("Loading DuckDB extensions: json");
        conn.query("INSTALL json;")
            .map_err(|e| LadybugError::Database(e.to_string()))?;
        conn.query("LOAD json;")
            .map_err(|e| LadybugError::Database(e.to_string()))?;

        info!("Loading DuckDB extensions: duckdb");
        conn.query("INSTALL duckdb;")
            .map_err(|e| LadybugError::Database(e.to_string()))?;
        conn.query("LOAD duckdb;")
            .map_err(|e| LadybugError::Database(e.to_string()))?;

        info!("Successfully connected to Ladybug database");
        Ok(())
    }

    fn connection(&self) -> Result<lbug::Connection<'_>, LadybugError> {
        lbug::Connection::new(&self.db).map_err(|e| LadybugError::Database(e.to_string()))
    }

    pub fn execute(&self, query: &str) -> Result<String, LadybugError> {
        info!("Executing query: {}...", &query[..query.len().min(100)]);

        let conn = self.connection()?;
        let result = conn
            .query(query)
            .map_err(|e| LadybugError::QueryExecution(e.to_string()))?;

        let columns = result.get_column_names();
        let mut rows: Vec<Vec<String>> = Vec::new();
        let mut total_rows: usize = 0;

        for row in result {
            if total_rows >= self.max_rows {
                break;
            }
            let string_row: Vec<String> = row.iter().map(std::string::ToString::to_string).collect();
            rows.push(string_row);
            total_rows += 1;
        }

        if rows.is_empty() {
            return Ok("Query executed successfully. No rows returned.".to_string());
        }

        let mut table = Table::new();
        table.load_preset(ASCII_FULL);
        table.set_header(&columns);
        for row in &rows {
            table.add_row(row);
        }

        let mut output = table.to_string();

        info!("Query returned {total_rows} rows");

        let char_truncated = output.len() > self.max_chars;
        if char_truncated {
            output.truncate(self.max_chars);
            let _ = write!(output, "\n\nOutput truncated at {} characters.", self.max_chars);
        }

        Ok(output)
    }

    pub fn get_schema(&self) -> Result<String, LadybugError> {
        let result = self.execute("CALL show_tables() RETURN *;")?;
        Ok(format!("Database Schema:\n{result}"))
    }
}
