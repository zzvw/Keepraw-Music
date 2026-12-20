use std::fs::{self, File, OpenOptions};
use std::io;
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

use sqlx::sqlite::SqliteConnectOptions;
use sqlx::{ConnectOptions, Connection};
use windows::Win32::Storage::FileSystem::FILE_SHARE_READ;

use crate::error::{AppError, AppResult};
use crate::paths::{AppPaths, PROFILE_AVATAR_FILE};

pub(super) fn import(root: &Path) -> AppResult<()> {
    if !empty(root)? {
        return Ok(());
    }
    let data = dirs::data_dir().ok_or(AppError::MissingAppDataDir)?;
    for legacy in [
        data.join("app.waveflow").join("waveflow"),
        data.join("app.waveflow"),
        data.join("waveflow"),
    ] {
        match fs::metadata(legacy.join("app.db")) {
            Ok(meta) if meta.is_file() => return import_from(root, &legacy),
            Ok(_) => {}
            Err(err) if err.kind() == io::ErrorKind::NotFound => {}
            Err(err) => return Err(err.into()),
        }
    }
    Ok(())
}

fn empty(root: &Path) -> io::Result<bool> {
    match fs::read_dir(root) {
        Ok(mut files) => Ok(files.next().transpose()?.is_none()),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(true),
        Err(err) => Err(err),
    }
}

fn import_from(root: &Path, legacy: &Path) -> AppResult<()> {
    let parent = root.parent().expect("app data root has a parent");
    fs::create_dir_all(parent)?;
    let lock = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(parent.join(".legacy-import.lock"))?;
    lock.lock()?;
    if !empty(root)? {
        return Ok(());
    }

    let staging = parent.join(format!(".legacy-import-{}", uuid::Uuid::new_v4()));
    fs::create_dir(&staging)?;
    let result = (|| {
        // Do not start the async runtime before the renderer sets its environment.
        std::thread::scope(|scope| {
            scope
                .spawn(|| {
                    tokio::runtime::Builder::new_current_thread()
                        .enable_all()
                        .build()?
                        .block_on(copy_data(legacy, &staging))
                })
                .join()
                .expect("legacy import thread panicked")
        })?;
        match fs::remove_dir(root) {
            Ok(()) => {}
            Err(err) if err.kind() == io::ErrorKind::NotFound => {}
            Err(err) => return Err(err.into()),
        }
        fs::rename(&staging, root)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_dir_all(&staging);
    }
    result
}

async fn copy_data(legacy: &Path, staging: &Path) -> AppResult<()> {
    let old = AppPaths::from_root(legacy.to_path_buf());
    let new = AppPaths::from_root(staging.to_path_buf());
    snapshot(&old.app_db, &new.app_db).await?;
    let mut app_db = SqliteConnectOptions::new()
        .filename(&new.app_db)
        .connect()
        .await?;
    let profiles: Vec<i64> = sqlx::query_scalar("SELECT id FROM profile")
        .fetch_all(&mut app_db)
        .await?;
    // Do not adopt or clean up cache directories belonging to the old app.
    sqlx::query(
        "DELETE FROM app_setting WHERE key IN ('storage.cache_root', 'storage.cache_root_pending_cleanup')",
    )
    .execute(&mut app_db)
    .await?;
    app_db.close().await?;

    for id in profiles {
        fs::create_dir_all(new.profile_dir(id))?;
        snapshot(&old.profile_db(id), &new.profile_db(id)).await?;
        copy_optional(
            &old.profile_dir(id).join(PROFILE_AVATAR_FILE),
            &new.profile_avatar(id),
        )?;
        copy_files(&old.profile_artwork_dir(id), &new.profile_artwork_dir(id))?;
    }
    copy_files(&old.avatars_dir, &new.avatars_dir)?;
    copy_files(&old.metadata_artwork_dir, &new.metadata_artwork_dir)?;

    // Keep the remembered renderer, not the old process's crash marker.
    match fs::read(legacy.join("renderer.json")) {
        Ok(bytes) => {
            if let Ok(value) = serde_json::from_slice::<serde_json::Value>(&bytes) {
                if let Some(mode @ ("gpu" | "software")) = value["remembered"].as_str() {
                    fs::write(
                        staging.join("renderer.json"),
                        format!(r#"{{"remembered":"{mode}"}}"#),
                    )?;
                }
            }
        }
        Err(err) if err.kind() == io::ErrorKind::NotFound => {}
        Err(err) => return Err(err.into()),
    }
    Ok(())
}

fn read_excluding_writers(path: &Path) -> io::Result<File> {
    OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ.0)
        .open(path)
}

async fn snapshot(source: &Path, target: &Path) -> AppResult<()> {
    let raw = target.with_extension("import");
    let sidecar = |base: &Path, suffix: &str| {
        let mut name = base.as_os_str().to_os_string();
        name.push(suffix);
        PathBuf::from(name)
    };
    {
        // Even a read-only SQLite connection can write shared-memory state.
        // Block writers while copying the database and journal into our own directory.
        let mut db = read_excluding_writers(source)?;
        for suffix in ["-wal", "-journal"] {
            match read_excluding_writers(&sidecar(source, suffix)) {
                Ok(mut file) => io::copy(&mut file, &mut File::create(sidecar(&raw, suffix))?)?,
                Err(err) if err.kind() == io::ErrorKind::NotFound => continue,
                Err(err) => return Err(err.into()),
            };
        }
        io::copy(&mut db, &mut File::create(&raw)?)?;
    }
    let mut conn = SqliteConnectOptions::new().filename(&raw).connect().await?;
    sqlx::query("VACUUM main INTO ?")
        .bind(target.to_string_lossy().into_owned())
        .execute(&mut conn)
        .await?;
    conn.close().await?;
    fs::remove_file(&raw)?;

    let mut copy = SqliteConnectOptions::new()
        .filename(target)
        .immutable(true)
        .connect()
        .await?;
    let report: Vec<String> = sqlx::query_scalar("PRAGMA integrity_check")
        .fetch_all(&mut copy)
        .await?;
    copy.close().await?;
    if report != ["ok"] {
        return Err(AppError::Other(format!(
            "{}: {}",
            source.display(),
            report.join("; ")
        )));
    }
    Ok(())
}

fn copy_optional(source: &Path, target: &Path) -> io::Result<()> {
    match fs::copy(source, target) {
        Ok(_) => Ok(()),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(err) => Err(err),
    }
}

fn copy_files(source: &Path, target: &Path) -> io::Result<()> {
    let entries = match fs::read_dir(source) {
        Ok(entries) => entries,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(err) => return Err(err),
    };
    fs::create_dir_all(target)?;
    for entry in entries {
        let entry = entry?;
        if entry.file_type()?.is_file() {
            fs::copy(entry.path(), target.join(entry.file_name()))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::sqlite::SqliteJournalMode;

    #[tokio::test]
    async fn imports_committed_wal_rows_without_touching_old_data() {
        let temp = tempfile::tempdir().unwrap();
        let old = temp.path().join("old");
        let live = temp.path().join("live.db");
        let new = temp.path().join("new");
        fs::create_dir(&old).unwrap();
        fs::create_dir(&new).unwrap();

        let mut conn = SqliteConnectOptions::new()
            .filename(&live)
            .create_if_missing(true)
            .journal_mode(SqliteJournalMode::Wal)
            .connect()
            .await
            .unwrap();
        sqlx::query("CREATE TABLE profile (id INTEGER PRIMARY KEY); CREATE TABLE app_setting (key TEXT, value TEXT);")
            .execute(&mut conn)
            .await
            .unwrap();
        sqlx::query("PRAGMA wal_checkpoint(TRUNCATE)")
            .execute(&mut conn)
            .await
            .unwrap();
        sqlx::query("INSERT INTO app_setting VALUES ('ui.theme', 'dark'), ('storage.cache_root', 'old-cache')")
            .execute(&mut conn)
            .await
            .unwrap();

        for suffix in ["", "-wal", "-shm"] {
            fs::copy(
                temp.path().join(format!("live.db{suffix}")),
                old.join(format!("app.db{suffix}")),
            )
            .unwrap();
        }
        conn.close().await.unwrap();
        let names = ["app.db", "app.db-wal", "app.db-shm"];
        let before = names.map(|name| fs::read(old.join(name)).unwrap());
        import_from(&new, &old).unwrap();
        assert_eq!(before, names.map(|name| fs::read(old.join(name)).unwrap()));
        assert_eq!(fs::read_dir(&old).unwrap().count(), names.len());

        let mut conn = SqliteConnectOptions::new()
            .filename(new.join("app.db"))
            .connect()
            .await
            .unwrap();
        let settings: Vec<(String, String)> = sqlx::query_as("SELECT key, value FROM app_setting")
            .fetch_all(&mut conn)
            .await
            .unwrap();
        assert_eq!(settings, [("ui.theme".to_owned(), "dark".to_owned())]);
        conn.close().await.unwrap();
        let original = fs::read(new.join("app.db")).unwrap();
        import_from(&new, &temp.path().join("missing")).unwrap();
        assert_eq!(fs::read(new.join("app.db")).unwrap(), original);
    }

    #[test]
    fn failed_copy_leaves_empty_destination_retryable() {
        let temp = tempfile::tempdir().unwrap();
        let old = temp.path().join("old");
        let new = temp.path().join("new");
        fs::create_dir(&old).unwrap();
        fs::write(old.join("app.db"), b"not a database").unwrap();
        assert!(import_from(&new, &old).is_err());
        assert!(empty(&new).unwrap());
        assert_eq!(fs::read_dir(temp.path()).unwrap().count(), 2);
    }
}
