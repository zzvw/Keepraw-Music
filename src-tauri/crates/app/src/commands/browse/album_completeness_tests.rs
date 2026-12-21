use super::album_completeness_of;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::SqlitePool;
use std::str::FromStr;

/// The repo's own profile migrations, with `foreign_keys` on.
///
/// A hand-written fixture would let these clauses pass against a
/// schema the app never has -- which is how `album.album_artist_id`
/// survived being written down at all: the column does not exist.
async fn pool() -> SqlitePool {
    let options = keepraw_music_core::repository::sqlite::collation::register(
        SqliteConnectOptions::from_str(":memory:")
            .unwrap()
            .foreign_keys(true),
    );
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(options)
        .await
        .unwrap();
    sqlx::migrate!("../../migrations/profile")
        .run(&pool)
        .await
        .unwrap();
    pool
}

/// Four discs chosen for what they must *not* trigger:
///
/// - album 1 disc 3 numbered 20-22: complete, and the case that
///   `MAX > COUNT(DISTINCT)` reports as missing nineteen tracks;
/// - album 1 disc 1 numbered 1-2: proof the rule splits per disc
///   rather than per album;
/// - album 2 disc 1 numbered 1, 2, 4: the genuine hole;
/// - album 3 disc 1 with two tracks both claiming slot 8: a clash,
///   and deliberately not also a gap.
async fn seed(pool: &SqlitePool) {
    for statement in [
        "INSERT INTO library (id, name, color_id, icon_id, created_at, updated_at,
                                  hlc_wall, hlc_logical)
             VALUES (1, 'L', 1, 1, 0, 0, 0, 0)",
        "INSERT INTO artist (id, name, canonical_name) VALUES (1, 'A', 'a')",
        "INSERT INTO album (id, title, canonical_title, artist_id, year, is_compilation)
             VALUES (1, 'Box Set', 'box set', 1, 1999, 0)",
        "INSERT INTO album (id, title, canonical_title, artist_id, year, is_compilation)
             VALUES (2, 'Gappy', 'gappy', 1, 2000, 0)",
        "INSERT INTO album (id, title, canonical_title, artist_id, year, is_compilation)
             VALUES (3, 'Clashing', 'clashing', 1, 2001, 0)",
    ] {
        sqlx::raw_sql(statement).execute(pool).await.unwrap();
    }

    for (id, album, disc, number) in [
        (1i64, 1i64, 3i64, 20i64),
        (2, 1, 3, 21),
        (3, 1, 3, 22),
        (4, 1, 1, 1),
        (5, 1, 1, 2),
        (6, 2, 1, 1),
        (7, 2, 1, 2),
        (8, 2, 1, 4),
        (9, 3, 1, 8),
        (10, 3, 1, 8),
    ] {
        sqlx::query(
            "INSERT INTO track (id, library_id, file_path, file_hash, file_size,
                                    file_modified, title, album_id, disc_number,
                                    track_number, primary_artist, duration_ms, added_at,
                                    is_available, hlc_wall, hlc_logical, rating_hlc_wall,
                                    rating_hlc_logical)
                 VALUES (?, 1, ?, ?, 1, 0, ?, ?, ?, ?, 1, 300000, 0, 1, 0, 0, 0, 0)",
        )
        .bind(id)
        .bind(format!("/m/{id}.flac"))
        .bind(format!("h{id}"))
        .bind(format!("T{id}"))
        .bind(album)
        .bind(disc)
        .bind(number)
        .execute(pool)
        .await
        .unwrap();
        sqlx::query("INSERT INTO track_artist (track_id, artist_id, position) VALUES (?, 1, 0)")
            .bind(id)
            .execute(pool)
            .await
            .unwrap();
    }
}

/// The ids one category holds, through the exact query the command
/// runs -- clause, wrapper and bound parameters alike.

#[tokio::test]
async fn missing_ends_are_found_by_the_numbers_and_the_totals() {
    let pool = pool().await;
    seed(&pool).await;
    for statement in [
        "INSERT INTO album (id, title, canonical_title, artist_id, year, is_compilation)
             VALUES (4, 'No Opener', 'no opener', 1, 2002, 0)",
        "INSERT INTO album (id, title, canonical_title, artist_id, year, is_compilation)
             VALUES (5, 'No Closer', 'no closer', 1, 2003, 0)",
        "INSERT INTO album (id, title, canonical_title, artist_id, year, is_compilation)
             VALUES (6, 'Whole', 'whole', 1, 2004, 0)",
    ] {
        sqlx::raw_sql(statement).execute(&pool).await.unwrap();
    }
    for (id, album, number, total) in [
        (20i64, 4i64, 2i64, None::<i64>),
        (21, 4, 3, None),
        (22, 4, 4, None),
        (23, 4, 5, None),
        (24, 5, 1, Some(4)),
        (25, 5, 2, Some(4)),
        (26, 5, 3, Some(4)),
        (27, 6, 1, Some(3)),
        (28, 6, 2, Some(3)),
        (29, 6, 3, Some(3)),
    ] {
        sqlx::query(
            "INSERT INTO track (id, library_id, file_path, file_hash, file_size,
                                    file_modified, title, album_id, track_number,
                                    track_total, primary_artist, duration_ms, added_at,
                                    is_available, hlc_wall, hlc_logical, rating_hlc_wall,
                                    rating_hlc_logical)
                 VALUES (?, 1, ?, ?, 1, 0, ?, ?, ?, ?, 1, 300000, 0, 1, 0, 0, 0, 0)",
        )
        .bind(id)
        .bind(format!("/m/{id}.flac"))
        .bind(format!("h{id}"))
        .bind(format!("T{id}"))
        .bind(album)
        .bind(number)
        .bind(total)
        .execute(&pool)
        .await
        .unwrap();
    }
    // The album page's reading of the same rows.
    let opener = album_completeness_of(&pool, 4).await.unwrap();
    assert_eq!(opener.discs[0].tracks, [1]);
    let closer = album_completeness_of(&pool, 5).await.unwrap();
    assert_eq!(closer.discs[0].tracks, [4]);
    assert!(album_completeness_of(&pool, 6).await.unwrap().is_complete());
    let gap = album_completeness_of(&pool, 2).await.unwrap();
    assert_eq!(gap.discs[0].tracks, [3]);
    assert!(!gap.missing_at_the_ends());
}
