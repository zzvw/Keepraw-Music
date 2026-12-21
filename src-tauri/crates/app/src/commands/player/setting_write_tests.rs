//! A setting command writes into the profile its control was acted on, or
//! nowhere (issue #996).

use sqlx::SqlitePool;
use tokio::sync::RwLock;

use crate::state::{while_profile_is, ActiveProfile};

/// A profile database with the repo's migrations, `foreign_keys` on as on
/// every profile pool.
async fn profile_db(dir: &std::path::Path, name: &str) -> SqlitePool {
    use sqlx::sqlite::SqliteConnectOptions;
    use std::str::FromStr;
    let opts = SqliteConnectOptions::from_str(&format!("sqlite://{}", dir.join(name).display()))
        .unwrap()
        .create_if_missing(true)
        .foreign_keys(true);
    let pool = SqlitePool::connect_with(opts).await.unwrap();
    sqlx::migrate!("../../migrations/profile")
        .run(&pool)
        .await
        .unwrap();
    pool
}

#[tokio::test]
async fn the_engine_step_runs_only_for_the_active_profile() {
    // The guard `save_then_apply` puts around the engine step, after the
    // save: once profile 2 is active, a step for profile 1 is skipped, so
    // a command that saved into profile 1 just before the switch cannot
    // overwrite profile 2's restore.
    let dir = tempfile::tempdir().unwrap();
    let a = profile_db(dir.path(), "a.db").await;
    let b = profile_db(dir.path(), "b.db").await;
    let slot = RwLock::new(Some(ActiveProfile::for_test(1, a)));

    *slot.write().await = Some(ActiveProfile::for_test(2, b));

    assert_eq!(while_profile_is(&slot, Some(1), || ()).await, None);
    assert_eq!(while_profile_is(&slot, Some(2), || 7).await, Some(7));
    assert_eq!(while_profile_is(&slot, None, || ()).await, None);
}
