use std::cell::RefCell;

use wasm_bindgen::JsCast;
use web_sys::{
    AudioContext, BiquadFilterType, Blob, BlobPropertyBag, HtmlAnchorElement, OscillatorType,
    SpeechSynthesisUtterance, Url,
};

/// Ambient soundscape presets matching Taskia's 5 offline audio generators.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundscapePreset {
    Freq528Hz,
    BinauralAlpha,
    DeepZen432,
    BrownNoise,
    SleepDelta,
}

impl SoundscapePreset {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Freq528Hz => "528Hz Foco",
            Self::BinauralAlpha => "Alfa 10Hz",
            Self::DeepZen432 => "Zen 432Hz",
            Self::BrownNoise => "Ruido Marrón",
            Self::SleepDelta => "Delta 2Hz",
        }
    }

    #[must_use]
    pub const fn next_focus_preset(self) -> Self {
        match self {
            Self::Freq528Hz => Self::BinauralAlpha,
            Self::BinauralAlpha => Self::DeepZen432,
            Self::DeepZen432 => Self::BrownNoise,
            Self::BrownNoise => Self::SleepDelta,
            Self::SleepDelta => Self::Freq528Hz,
        }
    }
}

thread_local! {
    static ACTIVE_AMBIENT_CTX: RefCell<Option<AudioContext>> = const { RefCell::new(None) };
    static TRACE_HUM_STATE: RefCell<Option<(AudioContext, web_sys::OscillatorNode)>> =
        const { RefCell::new(None) };
}

fn new_audio_ctx() -> Option<AudioContext> {
    AudioContext::new().ok()
}

/// Plays a pure sine or triangle chime with exponential decay (breathing, celebration, notifications, rest timer).
pub fn play_tone(
    start_hz: f32,
    end_hz: Option<f32>,
    duration_secs: f64,
    gain_peak: f32,
    triangle: bool,
) {
    let Some(ctx) = new_audio_ctx() else {
        return;
    };
    let (Ok(osc), Ok(gain)) = (ctx.create_oscillator(), ctx.create_gain()) else {
        return;
    };
    osc.set_type(if triangle {
        OscillatorType::Triangle
    } else {
        OscillatorType::Sine
    });

    let now = ctx.current_time();
    let _ = osc.frequency().set_value_at_time(start_hz, now);
    if let Some(target_hz) = end_hz {
        let _ = osc
            .frequency()
            .exponential_ramp_to_value_at_time(target_hz, now + duration_secs * 0.6);
    }

    let _ = gain.gain().set_value_at_time(gain_peak, now);
    let _ = gain
        .gain()
        .exponential_ramp_to_value_at_time(0.0001, now + duration_secs);

    let _ = osc.connect_with_audio_node(&gain);
    let _ = gain.connect_with_audio_node(&ctx.destination());
    let _ = osc.start();
    let _ = osc.stop_with_when(now + duration_secs + 0.05);
}

/// Solfeggio pentatonic bubble chime (`[396, 432, 528, 639, 741, 852, 963]` Hz).
pub fn play_bubble_chime(scale_index: usize) {
    const SCALE: [f32; 7] = [396.0, 432.0, 528.0, 639.0, 741.0, 852.0, 963.0];
    let base = SCALE[scale_index % SCALE.len()];
    play_tone(base, Some(base * 1.04), 0.75, 0.09, false);
}

/// Staggered 4-note Zen completion chord (`432, 528, 648, 864` Hz).
pub fn play_zen_completion_chord() {
    for &freq in &[432.0_f32, 528.0, 648.0, 864.0] {
        play_tone(freq, None, 1.4, 0.05, false);
    }
}

/// C5 -> C6 dopamine completion chime.
pub fn play_celebration_chime() {
    play_tone(523.25, Some(1046.50), 0.38, 0.12, true);
}

/// 880Hz -> 1320Hz inter-set rest completion bell.
pub fn play_rest_bell() {
    play_tone(880.0, Some(1320.0), 0.5, 0.12, false);
}

/// Starts a continuous offline ambient soundscape (528Hz, Binaural Alpha, Deep Zen 432Hz, Brown Noise, Sleep Delta).
pub fn start_ambient(preset: SoundscapePreset) {
    stop_ambient();
    let Some(ctx) = new_audio_ctx() else {
        return;
    };
    let now = ctx.current_time();
    let Ok(master) = ctx.create_gain() else {
        return;
    };
    let _ = master.gain().set_value_at_time(0.001, now);
    let _ = master
        .gain()
        .exponential_ramp_to_value_at_time(0.08, now + 1.0);
    let _ = master.connect_with_audio_node(&ctx.destination());

    match preset {
        SoundscapePreset::Freq528Hz => {
            if let (Ok(osc1), Ok(osc2), Ok(filter)) = (
                ctx.create_oscillator(),
                ctx.create_oscillator(),
                ctx.create_biquad_filter(),
            ) {
                filter.set_type(BiquadFilterType::Lowpass);
                let _ = filter.frequency().set_value_at_time(800.0, now);
                osc1.set_type(OscillatorType::Sine);
                let _ = osc1.frequency().set_value_at_time(528.0, now);
                osc2.set_type(OscillatorType::Sine);
                let _ = osc2.frequency().set_value_at_time(264.0, now);
                let _ = osc1.connect_with_audio_node(&filter);
                let _ = osc2.connect_with_audio_node(&filter);
                let _ = filter.connect_with_audio_node(&master);
                let _ = osc1.start();
                let _ = osc2.start();
            }
        }
        SoundscapePreset::BinauralAlpha | SoundscapePreset::SleepDelta => {
            let (left_hz, right_hz) = match preset {
                SoundscapePreset::BinauralAlpha => (216.0_f32, 226.0_f32),
                _ => (100.0_f32, 102.0_f32),
            };
            if let (Ok(osc_l), Ok(osc_r), Ok(pan_l), Ok(pan_r)) = (
                ctx.create_oscillator(),
                ctx.create_oscillator(),
                ctx.create_stereo_panner(),
                ctx.create_stereo_panner(),
            ) {
                let _ = osc_l.frequency().set_value_at_time(left_hz, now);
                let _ = osc_r.frequency().set_value_at_time(right_hz, now);
                let _ = pan_l.pan().set_value_at_time(-0.8, now);
                let _ = pan_r.pan().set_value_at_time(0.8, now);
                let _ = osc_l.connect_with_audio_node(&pan_l);
                let _ = osc_r.connect_with_audio_node(&pan_r);
                let _ = pan_l.connect_with_audio_node(&master);
                let _ = pan_r.connect_with_audio_node(&master);
                let _ = osc_l.start();
                let _ = osc_r.start();
            }
        }
        SoundscapePreset::DeepZen432 => {
            if let (Ok(osc), Ok(filter)) = (ctx.create_oscillator(), ctx.create_biquad_filter()) {
                osc.set_type(OscillatorType::Triangle);
                let _ = osc.frequency().set_value_at_time(432.0, now);
                filter.set_type(BiquadFilterType::Lowpass);
                let _ = filter.frequency().set_value_at_time(600.0, now);
                let _ = osc.connect_with_audio_node(&filter);
                let _ = filter.connect_with_audio_node(&master);
                let _ = osc.start();
            }
        }
        SoundscapePreset::BrownNoise => {
            let sample_rate = ctx.sample_rate();
            let frame_count = (sample_rate * 4.0) as u32;
            if let (Ok(buf), Ok(src), Ok(filter)) = (
                ctx.create_buffer(1, frame_count, sample_rate),
                ctx.create_buffer_source(),
                ctx.create_biquad_filter(),
            ) {
                let mut data = vec![0.0_f32; frame_count as usize];
                let mut last_out = 0.0_f32;
                for sample in &mut data {
                    let white = (js_sys::Math::random() as f32) * 2.0 - 1.0;
                    last_out = (last_out + 0.02 * white) / 1.02;
                    *sample = (last_out * 3.2).clamp(-1.0, 1.0);
                }
                let _ = buf.copy_to_channel(&data, 0);
                src.set_buffer(Some(&buf));
                src.set_loop(true);
                filter.set_type(BiquadFilterType::Lowpass);
                let _ = filter.frequency().set_value_at_time(450.0, now);
                let _ = src.connect_with_audio_node(&filter);
                let _ = filter.connect_with_audio_node(&master);
                let _ = src.start();
            }
        }
    }

    ACTIVE_AMBIENT_CTX.with(|slot| {
        *slot.borrow_mut() = Some(ctx);
    });
}

/// Stops any active ambient soundscape.
pub fn stop_ambient() {
    ACTIVE_AMBIENT_CTX.with(|slot| {
        if let Some(ctx) = slot.borrow_mut().take() {
            let _ = ctx.close();
        }
    });
}

/// Starts continuous 432Hz sine hum for Zen Path Tracing.
pub fn start_trace_hum(freq: f32) {
    stop_trace_hum();
    let Some(ctx) = new_audio_ctx() else {
        return;
    };
    let (Ok(osc), Ok(gain)) = (ctx.create_oscillator(), ctx.create_gain()) else {
        return;
    };
    let now = ctx.current_time();
    osc.set_type(OscillatorType::Sine);
    let _ = osc
        .frequency()
        .set_value_at_time(freq.clamp(220.0, 880.0), now);
    let _ = gain.gain().set_value_at_time(0.05, now);
    let _ = osc.connect_with_audio_node(&gain);
    let _ = gain.connect_with_audio_node(&ctx.destination());
    let _ = osc.start();
    TRACE_HUM_STATE.with(|slot| {
        *slot.borrow_mut() = Some((ctx, osc));
    });
}

/// Modulates active trace hum frequency smoothly.
pub fn update_trace_hum(freq: f32) {
    TRACE_HUM_STATE.with(|slot| {
        if let Some((ctx, osc)) = slot.borrow().as_ref() {
            let _ = osc.frequency().set_target_at_time(
                freq.clamp(220.0, 880.0),
                ctx.current_time(),
                0.05,
            );
        }
    });
}

/// Stops active trace hum.
pub fn stop_trace_hum() {
    TRACE_HUM_STATE.with(|slot| {
        if let Some((ctx, _)) = slot.borrow_mut().take() {
            let _ = ctx.close();
        }
    });
}

/// Speaks an English phrase using browser Web Speech API TTS (`en-US`).
pub fn speak_english(text: &str) {
    let Some(win) = web_sys::window() else {
        return;
    };
    let Ok(synth) = win.speech_synthesis() else {
        return;
    };
    synth.cancel();
    if let Ok(utterance) = SpeechSynthesisUtterance::new_with_text(text) {
        utterance.set_lang("en-US");
        utterance.set_rate(0.95);
        utterance.set_pitch(1.0);
        synth.speak(&utterance);
    }
}

/// Triggers tactile haptic feedback on supported mobile devices.
pub fn vibrate_ms(ms: u32) {
    if let Some(win) = web_sys::window() {
        let _ = win.navigator().vibrate_with_duration(ms);
    }
}

/// Triggers multi-pulse haptic celebration pattern (`[40, 30, 80]`).
pub fn vibrate_celebrate() {
    if let Some(win) = web_sys::window() {
        let pattern = js_sys::Array::new();
        pattern.push(&wasm_bindgen::JsValue::from(40));
        pattern.push(&wasm_bindgen::JsValue::from(30));
        pattern.push(&wasm_bindgen::JsValue::from(80));
        let _ = win.navigator().vibrate_with_pattern(&pattern);
    }
}

/// Downloads a JSON backup string as a local file (`taskia-backup-YYYY-MM-DD.json`).
pub fn download_json_file(filename: &str, json_text: &str) {
    let Some(win) = web_sys::window() else {
        return;
    };
    let Some(doc) = win.document() else {
        return;
    };
    let parts = js_sys::Array::new();
    parts.push(&wasm_bindgen::JsValue::from_str(json_text));
    let opts = BlobPropertyBag::new();
    opts.set_type("application/json");
    let Ok(blob) = Blob::new_with_str_sequence_and_options(&parts, &opts) else {
        return;
    };
    let Ok(url) = Url::create_object_url_with_blob(&blob) else {
        return;
    };
    if let Ok(el) = doc.create_element("a")
        && let Ok(anchor) = el.dyn_into::<HtmlAnchorElement>()
    {
        anchor.set_href(&url);
        anchor.set_download(filename);
        anchor.click();
    }
    let _ = Url::revoke_object_url(&url);
}

/// Copies text to the browser clipboard.
pub fn copy_to_clipboard(text: &str) {
    if let Some(win) = web_sys::window() {
        let _ = win.navigator().clipboard().write_text(text);
    }
}
