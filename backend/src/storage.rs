use std::{env, path::PathBuf};

use sqlx::{
    SqlitePool,
    sqlite::{SqliteConnectOptions, SqlitePoolOptions},
};

fn data_dir() -> Result<PathBuf, Box<dyn std::error::Error + Send + Sync>> {
    if let Some(path) = env::var_os("MUSE_HUB_DATA_DIR") {
        return Ok(PathBuf::from(path));
    }
    let mut path =
        dirs::data_local_dir().ok_or("could not determine local application data directory")?;
    path.push("MuseHub");
    Ok(path)
}

pub fn profiles_directory() -> Result<PathBuf, Box<dyn std::error::Error + Send + Sync>> {
    Ok(data_dir()?.join("profiles"))
}

pub fn validate_profile_path(
    path: &std::path::Path,
) -> Result<PathBuf, Box<dyn std::error::Error + Send + Sync>> {
    let root = profiles_directory()?;
    std::fs::create_dir_all(&root)?;
    let canonical_root = root.canonicalize()?;
    let canonical_path = path.canonicalize()?;
    if !canonical_path.starts_with(&canonical_root) || canonical_path == canonical_root {
        return Err(
            "profile path must be an existing child of the managed profiles directory".into(),
        );
    }
    Ok(canonical_path)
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
