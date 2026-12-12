use crate::letter::Gesture;
use mirui::audio::{AudioBank, AudioTone, Waveform};
pub static BANK: AudioBank = AudioBank::new(&[]);
pub fn chord(what: Gesture, seed: u32) -> [AudioTone; 4] {
    use Waveform::{Sine, Triangle};
    const SCALE: [u8; 10] = [48, 50, 51, 55, 58, 60, 62, 63, 67, 70];
    let key = SCALE[seed as usize % SCALE.len()];
    let tone =
        |pitch, form, dur, gain, ms| AudioTone::new(pitch, form, dur, gain).with_delay_ms(ms);
    match what {
        Gesture::Eat => [
            tone(key + 24, Triangle, 86, 100, 0),
            tone(key + 12, Sine, 280, 158, 52),
            tone(key, Sine, 890, 153, 147),
            tone(key - 12, Sine, 1060, 99, 279),
        ],
        Gesture::Give => [
            tone(key - 12, Sine, 410, 118, 0),
            tone(key, Triangle, 350, 92, 58),
            tone(key + 7, Sine, 760, 126, 141),
            tone(key + 12, Sine, 910, 99, 226),
        ],
        Gesture::Free => [
            tone(36, Sine, 1600, 172, 0),
            tone(55, Triangle, 1490, 87, 240),
            tone(62, Sine, 1900, 132, 420),
            tone(75, Sine, 1732, 80, 680),
        ],
        Gesture::Sing | Gesture::Touch => [
            tone(key, Triangle, 720, 175, 0),
            tone(key + 12, Sine, 330, 137, 10),
            tone(key + 19, Sine, 550, 56, 65),
            tone(key, Sine, 995, 64, 207),
        ],
    }
}
