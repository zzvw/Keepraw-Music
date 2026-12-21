DELETE FROM app_setting
 WHERE key IN ('app.lastfm_api_key', 'app.lastfm_api_secret', 'metadata.bio_source', 'metadata.bio_language');
