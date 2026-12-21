//! Queries behind the local library's album and artist lists.

pub(super) fn library_albums_sql(order_clause: &str) -> String {
    format!(
        r#"
        SELECT source, id, title, artist_name, year, track_count, total_duration_ms,
               artwork_hash, artwork_format, max_bit_depth, max_sample_rate
          FROM (
            SELECT 'local'                             AS source,
                   CAST(al.id AS TEXT)                 AS id,
                   al.title                            AS title,
                   COALESCE(ar.name, al.album_artist)  AS artist_name,
                   al.year                             AS year,
                   COUNT(t.id)                         AS track_count,
                   COALESCE(SUM(t.duration_ms), 0)     AS total_duration_ms,
                   aw.hash                             AS artwork_hash,
                   aw.format                           AS artwork_format,
                   MAX(t.bit_depth)                    AS max_bit_depth,
                   MAX(t.sample_rate)                  AS max_sample_rate,
                   al.canonical_title                  AS sort_title,
                   COALESCE(ar.canonical_name, al.album_artist) AS sort_artist,
                   MIN(t.added_at)                     AS added_at
              FROM album al
              JOIN track t         ON t.album_id = al.id
              LEFT JOIN artist ar  ON ar.id = al.artist_id
              LEFT JOIN artwork aw ON aw.id = al.artwork_id
             WHERE (? IS NULL OR t.library_id = ?)
               AND t.is_available = 1
             GROUP BY al.id
          )
         {order_clause}
"#
    )
}

pub(super) fn library_artists_sql(order_clause: &str) -> String {
    format!(
        r#"
        SELECT source, id, name, track_count, album_count,
               artwork_hash, artwork_format, picture_url, picture_hash
          FROM (
            SELECT 'local'                     AS source,
                   CAST(ar.id AS TEXT)         AS id,
                   ar.name                     AS name,
                   COUNT(DISTINCT t.id)        AS track_count,
                   COUNT(DISTINCT t.album_id)  AS album_count,
                   aw.hash                     AS artwork_hash,
                   aw.format                   AS artwork_format,
                   da.picture_url              AS picture_url,
                   da.picture_hash             AS picture_hash,
                   ar.canonical_name           AS sort_name
              FROM artist ar
              JOIN track_artist ta ON ta.artist_id = ar.id
              JOIN track t         ON t.id = ta.track_id
              LEFT JOIN artwork aw ON aw.id = ar.artwork_id
              LEFT JOIN app.metadata_artist da ON da.deezer_id = ar.deezer_id
             WHERE (? IS NULL OR t.library_id = ?)
               AND t.is_available = 1
             GROUP BY ar.id
          )
         {order_clause}
"#
    )
}
