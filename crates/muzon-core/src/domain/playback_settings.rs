use crate::data::audio::pipeline::EQ_BAND_COUNT;
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PlaybackSettings {
    #[serde(default)]
    pub output_mode: OutputMode,
    #[serde(default)]
    pub output_device: Option<String>,
    /// 0 = gapless (no fade), > 0 = crossfade duration in seconds.
    pub crossfade_secs: f64,
    /// 10-band equalizer gains in dB, roughly -24..12 each.
    pub eq_gains: [f64; EQ_BAND_COUNT],
    /// Absent from files written before it existed; without the default those
    /// would fail to parse and take the EQ down with them.
    #[serde(default)]
    pub replay_gain: ReplayGainSettings,
}

/// Requested routing policy, never proof of sample identity at hardware.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum OutputMode {
    #[default]
    Normal,
    BitPerfect,
}

/// Accept only direct ALSA PCM identifiers. Numeric card indexes are accepted
/// for manual selection; enumeration prefers named CARD identifiers.
pub fn validate_output_device(device: &str) -> Result<(), String> {
    let Some(rest) = device.strip_prefix("hw:") else {
        return Err("Требуется прямое ALSA-устройство hw:CARD=…,DEV=…".into());
    };
    let parts: Vec<_> = rest.split(',').collect();
    let valid = if let [card, dev] = parts.as_slice() {
        if let (Some(card), Some(dev)) = (card.strip_prefix("CARD="), dev.strip_prefix("DEV=")) {
            !card.is_empty()
                && card
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-')
                && !dev.is_empty()
                && dev.bytes().all(|c| c.is_ascii_digit())
        } else {
            parts
                .iter()
                .all(|p| !p.is_empty() && p.bytes().all(|c| c.is_ascii_digit()))
        }
    } else {
        false
    };
    if valid {
        Ok(())
    } else {
        Err("Некорректный идентификатор ALSA hw:".into())
    }
}

pub const EQ_MIN_DB: f64 = -24.0;
pub const EQ_MAX_DB: f64 = 12.0;
pub const MAX_CROSSFADE_SECS: f64 = 12.0;
pub const EQ_FREQUENCIES_HZ: [u32; EQ_BAND_COUNT] =
    [29, 59, 119, 237, 474, 947, 1889, 3770, 7523, 15011];

/// A field-level edit cannot overwrite another control's newer value.
#[derive(Debug, Clone)]
pub enum PlaybackEdit {
    EqBand { index: usize, gain: f64 },
    Equalizer([f64; EQ_BAND_COUNT]),
    Crossfade(f64),
    ReplayGainMode(ReplayGainMode),
    Preamp(f64),
    OutputMode(OutputMode),
    OutputDevice(Option<String>),
    Reset,
}
impl PlaybackEdit {
    pub fn apply(&self, current: &PlaybackSettings) -> Result<PlaybackSettings, String> {
        let mut next = current.clone();
        match self.clone() {
            Self::EqBand { index, gain } => {
                if !gain.is_finite() {
                    return Err("Усиление должно быть конечным числом".into());
                }
                *next
                    .eq_gains
                    .get_mut(index)
                    .ok_or("Неизвестная полоса эквалайзера")? = gain;
            }
            Self::Equalizer(gains) => {
                if gains.iter().any(|v| !v.is_finite()) {
                    return Err("Усиление должно быть конечным числом".into());
                }
                next.eq_gains = gains;
            }
            Self::Crossfade(secs) => {
                if !secs.is_finite() {
                    return Err("Длительность должна быть конечным числом".into());
                }
                next.crossfade_secs = secs;
            }
            Self::ReplayGainMode(mode) => next.replay_gain.mode = mode,
            Self::Preamp(db) => {
                if !db.is_finite() {
                    return Err("Предусиление должно быть конечным числом".into());
                }
                next.replay_gain.preamp_db = db;
            }
            Self::OutputMode(mode) => {
                if mode == OutputMode::BitPerfect {
                    validate_output_device(
                        next.output_device
                            .as_deref()
                            .ok_or("Выберите ALSA-устройство")?,
                    )?;
                }
                next.output_mode = mode;
            }
            Self::OutputDevice(device) => {
                if let Some(id) = &device {
                    validate_output_device(id)?;
                }
                if device.is_none() && next.output_mode == OutputMode::BitPerfect {
                    return Err("Для BitPerfect требуется ALSA-устройство".into());
                }
                next.output_device = device;
            }
            Self::Reset => {
                let defaults = PlaybackSettings::default_settings();
                next.crossfade_secs = defaults.crossfade_secs;
                next.eq_gains = defaults.eq_gains;
                next.replay_gain = defaults.replay_gain;
            }
        }
        Ok(next.normalized())
    }
}

impl PlaybackSettings {
    pub fn normalized(&self) -> Self {
        let finite = |v: f64| if v.is_finite() { v } else { 0.0 };
        Self {
            output_mode: self.output_mode,
            output_device: self.output_device.clone(),
            crossfade_secs: finite(self.crossfade_secs).clamp(0.0, MAX_CROSSFADE_SECS),
            eq_gains: self.eq_gains.map(|v| finite(v).clamp(EQ_MIN_DB, EQ_MAX_DB)),
            replay_gain: self.replay_gain.normalized(),
        }
    }

    pub fn default_settings() -> Self {
        Self {
            output_mode: OutputMode::Normal,
            output_device: None,
            crossfade_secs: 0.0,
            eq_gains: [0.0; EQ_BAND_COUNT],
            replay_gain: ReplayGainSettings::default(),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum ReplayGainMode {
    /// Off by default: turning it on makes most music several dB quieter,
    /// which should be the listener's choice rather than a surprise.
    #[default]
    Off,
    /// Every track at the same loudness.
    Track,
    /// Albums at the same loudness, keeping the dynamics between their tracks.
    Album,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ReplayGainSettings {
    pub mode: ReplayGainMode,
    /// Added on top of the tagged gain, in dB. ReplayGain's reference level is
    /// fairly quiet, so this is the knob for bringing it back up.
    pub preamp_db: f64,
}

pub const MIN_PREAMP_DB: f64 = -6.0;
pub const MAX_PREAMP_DB: f64 = 12.0;

impl ReplayGainSettings {
    pub fn normalized(self) -> Self {
        Self {
            preamp_db: if self.preamp_db.is_finite() {
                self.preamp_db.clamp(MIN_PREAMP_DB, MAX_PREAMP_DB)
            } else {
                0.0
            },
            ..self
        }
    }
}

/// What a stream's tags say about its loudness. Every field is optional:
/// files tagged by different tools carry any subset of them.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct StreamGains {
    pub track_gain: Option<f64>,
    pub track_peak: Option<f64>,
    pub album_gain: Option<f64>,
    pub album_peak: Option<f64>,
}

/// The linear volume factor to play a stream at.
///
/// Album mode falls back to the track values and vice versa, so a file tagged
/// only one way still gets levelled. Untagged streams play as they are: there
/// is nothing to go on, and guessing would be wrong in both directions. The
/// peak, where known, caps the gain so levelling a quiet track up never clips.
pub fn gain_factor(settings: ReplayGainSettings, gains: &StreamGains) -> f64 {
    let (gain, peak) = match settings.mode {
        ReplayGainMode::Off => return 1.0,
        ReplayGainMode::Track => (
            gains.track_gain.or(gains.album_gain),
            gains.track_peak.or(gains.album_peak),
        ),
        ReplayGainMode::Album => (
            gains.album_gain.or(gains.track_gain),
            gains.album_peak.or(gains.track_peak),
        ),
    };
    let Some(gain) = gain else {
        return 1.0;
    };
    let factor = 10f64.powf((gain + settings.preamp_db) / 20.0);
    match peak {
        Some(peak) if peak > 0.0 => factor.min(1.0 / peak),
        _ => factor,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reset_effects_preserves_output_routing() {
        for mode in [OutputMode::Normal, OutputMode::BitPerfect] {
            let mut before = PlaybackSettings::default_settings();
            before.output_mode = mode;
            before.output_device = Some("hw:CARD=USB,DEV=0".into());
            before.crossfade_secs = 4.0;
            before.eq_gains[0] = 5.0;
            before.replay_gain.preamp_db = 3.0;
            let reset = PlaybackEdit::Reset.apply(&before).unwrap();
            let mut expected = PlaybackSettings::default_settings();
            expected.output_mode = mode;
            expected.output_device = before.output_device;
            assert_eq!(reset, expected);
        }
    }

    fn settings(mode: ReplayGainMode, preamp_db: f64) -> ReplayGainSettings {
        ReplayGainSettings { mode, preamp_db }
    }

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-3
    }

    const TAGGED: StreamGains = StreamGains {
        track_gain: Some(-6.0),
        track_peak: Some(0.5),
        album_gain: Some(-3.0),
        album_peak: Some(0.9),
    };

    #[test]
    fn off_leaves_the_stream_alone() {
        assert_eq!(
            gain_factor(settings(ReplayGainMode::Off, 6.0), &TAGGED),
            1.0
        );
    }

    #[test]
    fn track_and_album_modes_use_their_own_gain() {
        // -6 dB is half the amplitude, -3 dB about 0.708
        assert!(close(
            gain_factor(settings(ReplayGainMode::Track, 0.0), &TAGGED),
            0.501
        ));
        assert!(close(
            gain_factor(settings(ReplayGainMode::Album, 0.0), &TAGGED),
            0.708
        ));
    }

    #[test]
    fn preamp_adds_to_the_tagged_gain() {
        assert!(close(
            gain_factor(settings(ReplayGainMode::Track, 6.0), &TAGGED),
            1.0
        ));
    }

    #[test]
    fn each_mode_falls_back_to_the_other_tag() {
        let only_track = StreamGains {
            track_gain: Some(-6.0),
            ..StreamGains::default()
        };
        assert!(close(
            gain_factor(settings(ReplayGainMode::Album, 0.0), &only_track),
            0.501
        ));
    }

    #[test]
    fn untagged_streams_play_unchanged() {
        let none = StreamGains::default();
        assert_eq!(
            gain_factor(settings(ReplayGainMode::Track, 6.0), &none),
            1.0
        );
    }

    #[test]
    fn the_peak_caps_a_boost_so_it_cannot_clip() {
        let quiet = StreamGains {
            track_gain: Some(12.0),
            track_peak: Some(0.8),
            ..StreamGains::default()
        };
        // +12 dB would be ~3.98x; a 0.8 peak only has room for 1.25x
        assert!(close(
            gain_factor(settings(ReplayGainMode::Track, 0.0), &quiet),
            1.25
        ));
    }

    #[test]
    fn a_settings_file_from_before_replay_gain_still_loads() {
        let json = r#"{"crossfadeSecs": 2.0, "eqGains": [1,2,3,4,5,6,7,8,9,10]}"#;
        let parsed: PlaybackSettings = serde_json::from_str(json).unwrap();
        assert_eq!(parsed.eq_gains[9], 10.0);
        assert_eq!(parsed.replay_gain, ReplayGainSettings::default());
    }
    #[test]
    fn effect_edits_reject_nonfinite_values_and_preserve_other_controls() {
        let settings = PlaybackSettings::default_settings();
        assert!(PlaybackEdit::EqBand {
            index: 0,
            gain: f64::NAN
        }
        .apply(&settings)
        .is_err());
        assert!(PlaybackEdit::Crossfade(f64::INFINITY)
            .apply(&settings)
            .is_err());
        assert!(PlaybackEdit::Preamp(f64::NEG_INFINITY)
            .apply(&settings)
            .is_err());
        assert!(PlaybackEdit::EqBand {
            index: 10,
            gain: 0.0
        }
        .apply(&settings)
        .is_err());
        let settings = PlaybackEdit::Crossfade(99.0).apply(&settings).unwrap();
        let settings = PlaybackEdit::EqBand {
            index: 0,
            gain: -99.0,
        }
        .apply(&settings)
        .unwrap();
        assert_eq!(settings.crossfade_secs, MAX_CROSSFADE_SECS);
        assert_eq!(settings.eq_gains[0], EQ_MIN_DB);
    }
}

#[cfg(test)]
mod output_tests {
    use super::*;
    #[test]
    fn legacy_profiles_default_to_normal_and_round_trip_direct_settings() {
        let old = r#"{"crossfadeSecs":0,"eqGains":[0,0,0,0,0,0,0,0,0,0]}"#;
        let settings: PlaybackSettings = serde_json::from_str(old).unwrap();
        assert_eq!(settings.output_mode, OutputMode::Normal);
        assert_eq!(settings.output_device, None);
        let settings = PlaybackEdit::OutputDevice(Some("hw:CARD=USB,DEV=0".into()))
            .apply(&settings)
            .unwrap();
        let settings = PlaybackEdit::OutputMode(OutputMode::BitPerfect)
            .apply(&settings)
            .unwrap();
        let json = serde_json::to_string(&settings).unwrap();
        assert_eq!(
            serde_json::from_str::<PlaybackSettings>(&json).unwrap(),
            settings
        );
        assert!(PlaybackEdit::OutputDevice(None).apply(&settings).is_err());
    }
    #[test]
    fn only_direct_pcm_device_identifiers_are_accepted() {
        for id in ["hw:0,0", "hw:CARD=USB_DAC,DEV=0"] {
            assert!(validate_output_device(id).is_ok());
        }
        for id in [
            "default",
            "plughw:0,0",
            "hw:",
            "hw:CARD=,DEV=0",
            "hw:0",
            "hw:0,0\n",
            "hw:CARD=USB,DEV=-1",
            "hw:0,0,0",
        ] {
            assert!(validate_output_device(id).is_err(), "{id}");
        }
        assert!(PlaybackEdit::OutputMode(OutputMode::BitPerfect)
            .apply(&PlaybackSettings::default_settings())
            .is_err());
    }
}
