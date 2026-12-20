# Playback

Play tracks from the library, a playlist or a local file. The player exposes the queue, seek and volume controls, repeat and shuffle. On Windows, SMTC integrates system media keys. Local lyrics can come from embedded tags, adjacent lyrics files or a file selected for import.

The decoder publishes playback progress at most four times per second while playing. See the [audio architecture](../architecture/audio.md) for the decoder and output pipeline.
