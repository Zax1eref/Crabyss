//! Three tiny sounds, made on the spot. No audio files.

use web_sys::{AudioContext, OscillatorType};

thread_local! {
    static AUDIO: Option<AudioContext> = AudioContext::new().ok();
}

fn play(notes: &[(f32, f64)], shape: OscillatorType, volume: f32) {
    AUDIO.with(|audio| {
        let Some(ctx) = audio else { return };
        let _ = ctx.resume();
        let now = ctx.current_time();
        for (pitch, start) in notes {
            let (Ok(osc), Ok(gain)) = (ctx.create_oscillator(), ctx.create_gain()) else { return };
            osc.set_type(shape);
            osc.frequency().set_value(*pitch);
            let at = now + start;
            let _ = gain.gain().set_value_at_time(volume, at);
            let _ = gain.gain().exponential_ramp_to_value_at_time(0.0001, at + 0.28);
            let _ = osc.connect_with_audio_node(&gain);
            let _ = gain.connect_with_audio_node(&ctx.destination());
            let _ = osc.start_with_when(at);
            let _ = osc.stop_with_when(at + 0.3);
        }
    });
}

pub fn win() {
    play(&[(523.0, 0.0), (659.0, 0.09), (784.0, 0.18), (1047.0, 0.27)], OscillatorType::Triangle, 0.16);
}

pub fn miss() {
    play(&[(196.0, 0.0), (165.0, 0.1)], OscillatorType::Sine, 0.18);
}
