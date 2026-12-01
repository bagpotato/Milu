use std::ptr::null_mut;
use std::sync::OnceLock;

use windows_sys::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT};

const SAMPLE_RATE: u32 = 22_050;

/// Efectos de sonido sintetizados en memoria (WAV 16-bit PCM).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundEffect {
    /// Ronroneo cálido y rítmico (~1.7 s) al acariciar o dormir.
    Purr,
    /// Maullido suave pidiendo comida o agua (~0.45 s).
    MeowBeg,
    /// Maullido/bufido molesto al marearse o enojarse (~0.40 s).
    MeowAngry,
    /// Trino corto feliz (~0.20 s) al rellenar cuencos o equipar accesorios.
    Chirp,
}

static PURR_WAV: OnceLock<Vec<u8>> = OnceLock::new();
static MEOW_BEG_WAV: OnceLock<Vec<u8>> = OnceLock::new();
static MEOW_ANGRY_WAV: OnceLock<Vec<u8>> = OnceLock::new();
static CHIRP_WAV: OnceLock<Vec<u8>> = OnceLock::new();

pub fn wav_bytes(effect: SoundEffect) -> &'static [u8] {
    match effect {
        SoundEffect::Purr => PURR_WAV.get_or_init(synth_purr_wav),
        SoundEffect::MeowBeg => MEOW_BEG_WAV.get_or_init(synth_meow_beg_wav),
        SoundEffect::MeowAngry => MEOW_ANGRY_WAV.get_or_init(synth_meow_angry_wav),
        SoundEffect::Chirp => CHIRP_WAV.get_or_init(synth_chirp_wav),
    }
}

/// Reproduce un efecto de sonido de forma asíncrona desde memoria si `enabled` es `true`.
pub fn play_sound(effect: SoundEffect, enabled: bool) {
    if !enabled {
        return;
    }
    let bytes = wav_bytes(effect);
    unsafe {
        let _ = PlaySoundW(
            bytes.as_ptr().cast(),
            null_mut(),
            SND_MEMORY | SND_ASYNC | SND_NODEFAULT,
        );
    }
}

fn encode_pcm16_wav(samples: &[i16]) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let riff_len = 36 + data_len;
    let byte_rate = SAMPLE_RATE * 2;
    let mut out = Vec::with_capacity((44 + data_len) as usize);

    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&riff_len.to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes()); // PCM chunk size
    out.extend_from_slice(&1u16.to_le_bytes()); // AudioFormat = 1 (PCM)
    out.extend_from_slice(&1u16.to_le_bytes()); // NumChannels = 1 (Mono)
    out.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    out.extend_from_slice(&byte_rate.to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes()); // BlockAlign
    out.extend_from_slice(&16u16.to_le_bytes()); // BitsPerSample
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());

    for &s in samples {
        out.extend_from_slice(&s.to_le_bytes());
    }
    out
}

/// Sintetiza un ronroneo de gato (~1.7 s): pulsos suaves a ~26 Hz con armónicos cálidos y respiración.
fn synth_purr_wav() -> Vec<u8> {
    let duration_s = 1.70f32;
    let total = (SAMPLE_RATE as f32 * duration_s) as usize;
    let mut samples = Vec::with_capacity(total);
    let tau = std::f32::consts::TAU;
    let mut noise_state = 0x517C_C1B7u32;

    for i in 0..total {
        let t = i as f32 / SAMPLE_RATE as f32;
        let norm = t / duration_s;

        // Envolvente global suave de inhalación y exhalación
        let fade_in = (t / 0.14).clamp(0.0, 1.0);
        let fade_out = ((duration_s - t) / 0.22).clamp(0.0, 1.0);
        let breath = 0.65 + 0.35 * (norm * tau * 1.5).sin().abs();

        // Modulación rítmica del ronroneo (~25.5 Hz)
        let pulse_raw = 0.5 + 0.5 * (t * tau * 25.5).sin();
        let pulse = pulse_raw * pulse_raw;

        // Armónicos graves cálidos + ligero soplo filtrado
        let f1 = (t * tau * 25.5).sin() * 0.42;
        let f2 = (t * tau * 51.0).sin() * 0.34;
        let f3 = (t * tau * 76.5 + 0.4).sin() * 0.22;
        let f4 = (t * tau * 102.0).sin() * 0.12;
        let f5 = (t * tau * 153.0).sin() * 0.06;

        noise_state = noise_state.wrapping_mul(1664525).wrapping_add(1013904223);
        let white = ((noise_state >> 16) as f32 / 32768.0) - 1.0;
        let airy = white * 0.045 * pulse;

        let wave = (f1 + f2 + f3 + f4 + f5) * (0.35 + 0.65 * pulse) + airy;
        let env = fade_in * fade_out * breath * 0.38;
        let val = (wave * env * 32000.0).clamp(-32760.0, 32760.0) as i16;
        samples.push(val);
    }

    encode_pcm16_wav(&samples)
}

/// Sintetiza un maullido tierno pidiendo comida/agua (~0.45 s).
fn synth_meow_beg_wav() -> Vec<u8> {
    let duration_s = 0.46f32;
    let total = (SAMPLE_RATE as f32 * duration_s) as usize;
    let mut samples = Vec::with_capacity(total);
    let tau = std::f32::consts::TAU;
    let mut phase = 0.0f32;

    for i in 0..total {
        let t = i as f32 / SAMPLE_RATE as f32;
        let u = t / duration_s;

        // Curva de frecuencia vocal: sube de 560 Hz a 840 Hz y cae suavemente a 610 Hz
        let freq = if u < 0.32 {
            560.0 + (u / 0.32) * 280.0
        } else {
            840.0 - ((u - 0.32) / 0.68) * 230.0
        };
        let vibrato = (t * tau * 6.5).sin() * 8.0;
        phase += (freq + vibrato) * tau / SAMPLE_RATE as f32;

        let h1 = phase.sin() * 0.58;
        let h2 = (phase * 2.0 + 0.3).sin() * 0.28;
        let h3 = (phase * 3.0).sin() * 0.10;

        let attack = (t / 0.035).clamp(0.0, 1.0);
        let release = ((duration_s - t) / 0.11).clamp(0.0, 1.0);
        let env = attack * release * 0.32;
        let val = ((h1 + h2 + h3) * env * 32000.0).clamp(-32760.0, 32760.0) as i16;
        samples.push(val);
    }

    encode_pcm16_wav(&samples)
}

/// Sintetiza un maullido/bufido molesto (~0.40 s) cuando se marea o se enoja.
fn synth_meow_angry_wav() -> Vec<u8> {
    let duration_s = 0.40f32;
    let total = (SAMPLE_RATE as f32 * duration_s) as usize;
    let mut samples = Vec::with_capacity(total);
    let tau = std::f32::consts::TAU;
    let mut phase = 0.0f32;
    let mut noise_state = 0x9E37_79B9u32;

    for i in 0..total {
        let t = i as f32 / SAMPLE_RATE as f32;
        let u = t / duration_s;

        // Tono rasposo descendente con modulación rápida
        let freq = 720.0 - u * 310.0 + (t * tau * 28.0).sin() * 35.0;
        phase += freq * tau / SAMPLE_RATE as f32;

        noise_state = noise_state.wrapping_mul(1664525).wrapping_add(1013904223);
        let hiss = (((noise_state >> 16) as f32 / 32768.0) - 1.0) * 0.18;

        let vocal = phase.sin() * 0.50 + (phase * 2.0).sin() * 0.30 + (phase * 3.0).sin() * 0.18;
        let attack = (t / 0.02).clamp(0.0, 1.0);
        let release = ((duration_s - t) / 0.09).clamp(0.0, 1.0);
        let env = attack * release * 0.34;
        let val = ((vocal + hiss) * env * 32000.0).clamp(-32760.0, 32760.0) as i16;
        samples.push(val);
    }

    encode_pcm16_wav(&samples)
}

/// Sintetiza un trino corto alegre (~0.20 s) al rellenar cuencos o cambiar gorrito.
fn synth_chirp_wav() -> Vec<u8> {
    let duration_s = 0.20f32;
    let total = (SAMPLE_RATE as f32 * duration_s) as usize;
    let mut samples = Vec::with_capacity(total);
    let tau = std::f32::consts::TAU;
    let mut phase = 0.0f32;

    for i in 0..total {
        let t = i as f32 / SAMPLE_RATE as f32;
        let u = t / duration_s;
        let freq = 620.0 + u * 380.0 + (t * tau * 36.0).sin() * 24.0;
        phase += freq * tau / SAMPLE_RATE as f32;

        let wave = phase.sin() * 0.65 + (phase * 2.0).sin() * 0.25;
        let attack = (t / 0.018).clamp(0.0, 1.0);
        let release = ((duration_s - t) / 0.06).clamp(0.0, 1.0);
        let env = attack * release * 0.28;
        let val = (wave * env * 32000.0).clamp(-32760.0, 32760.0) as i16;
        samples.push(val);
    }

    encode_pcm16_wav(&samples)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn synthesized_wavs_have_valid_riff_headers_and_nonzero_audio() {
        for effect in [
            SoundEffect::Purr,
            SoundEffect::MeowBeg,
            SoundEffect::MeowAngry,
            SoundEffect::Chirp,
        ] {
            let wav = wav_bytes(effect);
            assert!(wav.len() > 1000, "{effect:?} wav too short");
            assert_eq!(&wav[0..4], b"RIFF");
            assert_eq!(&wav[8..12], b"WAVE");
            assert_eq!(&wav[12..16], b"fmt ");
            assert_eq!(&wav[36..40], b"data");
            assert!(
                wav[44..].iter().any(|&b| b != 0),
                "{effect:?} wav data is silent"
            );
        }
    }
}
