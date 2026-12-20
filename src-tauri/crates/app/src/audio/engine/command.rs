//! The commands the decoder thread accepts, and the intent every load
//! carries (#622).

use std::path::PathBuf;

use rtrb::Producer;

use super::super::replay_gain::TrackGain;
use super::super::state::SharedPlayback;

/// Sequence number identifying one playback intent (#622).
///
/// Every path that hands a track to the decoder prepares it
/// asynchronously first — a profile snapshot, queue reads, a ReplayGain
/// lookup — so two loads started close together reach the decoder in the
/// order their *preparation* finished, not the order they were asked for.
/// Pressing Play from a stopped player and then Next a few tens of
/// milliseconds later left whichever prepared slower in charge, and the
/// wrong track played.
///
/// Take one with [`AudioEngine::next_load_intent`] **when the intent
/// starts** — before the first await, not just before the send — and carry
/// it into the load command. The decoder drops any load older than the
/// newest one it has already been handed, so a preparation that finishes
/// late is discarded instead of overwriting a newer selection.
///
/// The field is private on purpose: a load command cannot be built without
/// asking the engine for an intent first. Seventeen sites send loads, and
/// serialising only the ones a bug report happens to name would leave the
/// rest reordering exactly as before while reading as though ordering were
/// guaranteed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct LoadIntent(u64);

impl LoadIntent {
    /// The raw sequence number, for logs and for the decoder's
    /// `AtomicU64` high-water mark.
    pub(crate) fn get(self) -> u64 {
        self.0
    }

    /// Claim the next intent from the engine's shared counter.
    ///
    /// Lives here rather than on [`SharedPlayback`] so the tuple field
    /// stays private to this module: a load command still cannot be built
    /// without asking for an intent. Takes the shared state because the
    /// decoder thread has that and no engine handle — it claims the
    /// auto-advance's intent at the moment a track ends.
    pub(crate) fn claim(shared: &SharedPlayback) -> Self {
        Self(
            shared
                .load_intents
                .fetch_add(1, std::sync::atomic::Ordering::AcqRel)
                + 1,
        )
    }

    /// Build an intent from a raw number — tests only. Production code
    /// goes through [`AudioEngine::next_load_intent`] so every intent on
    /// one engine comes from the same monotonic counter.
    #[cfg(test)]
    pub(crate) const fn from_raw(n: u64) -> Self {
        Self(n)
    }
}

/// Commands accepted by the decoder thread.
#[allow(dead_code)]
pub enum AudioCmd {
    LoadAndPlay {
        /// Ordering token for this load — see [`LoadIntent`].
        intent: LoadIntent,
        path: PathBuf,
        start_ms: u64,
        track_id: i64,
        duration_ms: u64,
        /// Identifies where the queue this track came from originated,
        /// so the analytics task can stamp the matching `play_event`
        /// row with the same source for later filtering.
        source_type: String,
        source_id: Option<i64>,
        /// What is known about this track's loudness: the gain in dB
        /// on the ReplayGain 2.0 scale and the linear peak, from the
        /// file's own tags when it has them and from `track_analysis`
        /// otherwise. `TrackGain::default()` carries neither, and the
        /// decoder then applies the user's fallback gain instead of
        /// leaving the signal untouched. Lookup is done at command
        /// time so the decoder thread stays out of the SQLite path.
        replay_gain: TrackGain,
    },
    /// Play a file the user opened without adding it to the library.
    LoadExternalFileAndPlay {
        intent: LoadIntent,
        path: PathBuf,
        start_ms: u64,
        track_id: i64,
        duration_ms: u64,
        title: Option<String>,
        artist: Option<String>,
        artwork_url: Option<String>,
        replay_gain: TrackGain,
    },
    Pause,
    Resume,
    /// Stop playing: what is still queued for the output is dropped unheard, and
    /// the state lands on `Idle`.
    Stop,
    /// Take the track away for an output rebuild, leaving the state and the pause
    /// as they are: the rebuild reads those after this, to decide what it owes the
    /// session, and sends the track back itself.
    Unload,
    Seek(u64),
    SetVolume(f32),
    SetNormalize(bool),
    SetMono(bool),
    /// Update the crossfade window length (ms). 0 disables crossfade.
    SetCrossfade(u32),
    /// Toggle whether the decoder applies the per-track ReplayGain
    /// factor when pushing samples to the ring.
    SetReplayGain(bool),
    /// Toggle gapless playback (sample-accurate hand-off between
    /// consecutive queued tracks when no crossfade is configured).
    SetGapless(bool),
    /// Update the playback speed multiplier. Pushed live so the
    /// decoder rebuilds the active stream's resampler and stretcher,
    /// which between them make the speed (`TimeShift`).
    SetSpeed(f32),
    /// Whether the speed leaves the pitch alone, or the pitch follows it.
    SetKeepPitch(bool),
    /// Transposition in semitones. Clamped on the way in.
    SetPitchSemitones(i32),
    /// Left / right balance in percent, `-100` (left) to `100` (right).
    /// Clamped on the way in.
    SetBalance(i32),
    /// Stereo width in percent, `0` (mono) to `200`; `100` is the
    /// source as it is. Clamped on the way in.
    SetStereoWidth(i32),
    /// Hand the decoder thread the next track to prefetch for
    /// crossfade. Sent by the analytics task in response to a
    /// `PrefetchNext` request from the decoder, and again whenever the
    /// queue changes after that ([`crate::audio::next_track`]): a second
    /// one for the same transition replaces the first.
    SetNextTrack {
        /// The track this one follows. The decoder takes it only while
        /// that track is the one playing: one prepared for a track that
        /// has since been replaced is dropped, never handed to the next.
        after: i64,
        path: PathBuf,
        track_id: i64,
        duration_ms: u64,
        source_type: String,
        source_id: Option<i64>,
        replay_gain: TrackGain,
        /// The transition's hints, worked out for this pair and stored by
        /// the decoder with the stream, so a replaced next never keeps the
        /// hints of the one it replaced: the same-album flag (smart
        /// crossfade, AutoMix), the dynamic crossfade length (0 for the
        /// static one) and the AutoMix fade `(start_us, end_us)`.
        same_album: bool,
        crossfade_ms: u32,
        automix_fade: Option<(u64, u64)>,
    },
    /// The queue no longer has a track after `after`: drop the one the
    /// decoder prepared for it, if any, and let the track end on its own.
    ClearNextTrack {
        after: i64,
    },
    /// Hand the decoder thread a fresh ring producer after the output
    /// thread was rebuilt on a different cpal device. The decoder
    /// drops its old producer (the consumer is already gone with the
    /// previous output thread) and pushes subsequent samples through
    /// the new one. Always preceded by a `Stop` so the decoder picks
    /// it up from the top-level idle loop, not mid-`play_track`.
    SwapProducer(Producer<f32>),
    /// Play the output test tone ([`super::super::test_tone`]) from the idle
    /// loop. Not a load: it carries no intent, is never recorded as the
    /// last load, and a rebuild never replays it.
    PlayTestTone,
    Shutdown,
}

// `rtrb::Producer` doesn't implement `Debug`, so the auto-derive
// would refuse to compile once `SwapProducer` was added. Hand-rolled
// Debug just prints the variant name + key scalar fields; nothing in
// the audio path actually relies on this output.
impl std::fmt::Debug for AudioCmd {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AudioCmd::LoadAndPlay {
                track_id,
                start_ms,
                intent,
                ..
            } => write!(
                f,
                "LoadAndPlay {{ track_id: {track_id}, start_ms: {start_ms}, intent: {} }}",
                intent.get()
            ),
            AudioCmd::LoadExternalFileAndPlay {
                track_id,
                start_ms,
                intent,
                ..
            } => write!(
                f,
                "LoadExternalFileAndPlay {{ track_id: {track_id}, start_ms: {start_ms}, intent: {} }}",
                intent.get()
            ),
            // `EpisodeLoad`'s own `Debug`, which holds no address.
            AudioCmd::Pause => write!(f, "Pause"),
            AudioCmd::Resume => write!(f, "Resume"),
            AudioCmd::Stop => write!(f, "Stop"),
            AudioCmd::Unload => write!(f, "Unload"),
            AudioCmd::Seek(ms) => write!(f, "Seek({ms})"),
            AudioCmd::SetVolume(v) => write!(f, "SetVolume({v})"),
            AudioCmd::SetNormalize(v) => write!(f, "SetNormalize({v})"),
            AudioCmd::SetMono(v) => write!(f, "SetMono({v})"),
            AudioCmd::SetCrossfade(v) => write!(f, "SetCrossfade({v})"),
            AudioCmd::SetReplayGain(v) => write!(f, "SetReplayGain({v})"),
            AudioCmd::SetGapless(v) => write!(f, "SetGapless({v})"),
            AudioCmd::SetSpeed(v) => write!(f, "SetSpeed({v})"),
            AudioCmd::SetKeepPitch(v) => write!(f, "SetKeepPitch({v})"),
            AudioCmd::SetPitchSemitones(v) => write!(f, "SetPitchSemitones({v})"),
            AudioCmd::SetBalance(v) => write!(f, "SetBalance({v})"),
            AudioCmd::SetStereoWidth(v) => write!(f, "SetStereoWidth({v})"),
            AudioCmd::SetNextTrack {
                after, track_id, ..
            } => {
                write!(f, "SetNextTrack {{ after: {after}, track_id: {track_id} }}")
            }
            AudioCmd::ClearNextTrack { after } => write!(f, "ClearNextTrack {{ after: {after} }}"),
            AudioCmd::SwapProducer(_) => write!(f, "SwapProducer(<producer>)"),
            AudioCmd::PlayTestTone => write!(f, "PlayTestTone"),
            AudioCmd::Shutdown => write!(f, "Shutdown"),
        }
    }
}

impl AudioCmd {
    /// The ordering token of a load command, `None` for everything else.
    ///
    /// Only the file loads are arbitrated: they are the commands that
    /// *replace* what is playing. Pause, Seek, a volume change and the
    /// rest act on whatever is current, so they are always meant for the
    /// state they find. `SetNextTrack` is deliberately absent too — it
    /// arms the gapless prefetch rather than taking over, and dropping one
    /// would cost a gapless hand-off to prevent nothing audible. It is
    /// ordered by what it follows instead: its `after` names the track it
    /// was prepared for, and the decoder drops it once that track is no
    /// longer the one playing.
    pub(crate) fn load_intent(&self) -> Option<LoadIntent> {
        match self {
            AudioCmd::LoadAndPlay { intent, .. }
            | AudioCmd::LoadExternalFileAndPlay { intent, .. } => Some(*intent),
            _ => None,
        }
    }
}
