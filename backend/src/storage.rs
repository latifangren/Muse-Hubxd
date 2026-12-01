use std::{env, path::PathBuf};

use sqlx::{SqlitePool, sqlite::{SqliteConnectOptions, SqlitePoolOptions}};

fn data_dir() -> Result<PathBuf, Box<dyn std::error::Error + Send + Sync>> {
    if let Some(path) = env::var_os("MUSE_HUB_DATA_DIR") {
        return Ok(PathBuf::from(path));
    }
    let mut path = dirs::data_local_dir().ok_or("could not determine local application data directory")?;
    path.push("MuseHub");
    Ok(path)
}

pub async fn open_database() -> Result<SqlitePool, Box<dyn std::error::Error + Send + Sync>> {
    let directory = data_dir()?;
    std::fs::create_dir_all(&directory)?;
    let database_path = directory.join("muse-hub.sqlite3");
    let options = SqliteConnectOptions::new()
        .filename(database_path)
        .create_if_missing(true)
        .foreign_keys(true);
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await?;
    sqlx::migrate!("../migrations").run(&pool).await?;
    Ok(pool)
}
