DELETE FROM auth_credential WHERE provider IN ('lastfm', 'listenbrainz');
DELETE FROM scrobble_queue WHERE provider IN ('lastfm', 'listenbrainz');
