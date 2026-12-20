# Synth

Retro one-shot sounds made in code, sfxr/NES style, with no sample files. One
oscillator, a pitch path, a volume envelope, two filters, and lo-fi effects. It
renders to samples, which are wrapped as a WAV and loaded as an engine sound.
Files: `src/engine/synth.rs` (render), `src/engine/audio.rs` (play, mute, file loading, looping music).

## Levers (`SoundParams`)

The "Sounds like" column is the practical guide.

| Lever | Default | Unit / range | Sounds like |
|---|---|---|---|
| wave | Square | see Waves | the basic character |
| freq | 440 | Hz | pitch. Low (100–200) = big/serious, high (800+) = small/fast |
| duty | 0.25 | 0.05–0.95, Square only | 0.5 = hollow/round, 0.25 = classic NES, 0.125 = thin/nasal |
| duty_sweep | 0 | per second | timbre that moves: "wah" |
| attack | 0.002 | s, min 0.0005 | 0 = click/pluck, longer = soft swell |
| hold | 0.03 | s | body length |
| release | 0.02 | s, min 0.001 | tail. Short = dry tick, long = ring |
| punch | 0 | 0–2 | louder start of hold: snappy, "pop" |
| slide | 0 | octaves/s | pitch sweep. + = rising chirp/jump, − = falling/laser/drop |
| slide_accel | 0 | octaves/s² | sweep that speeds up or turns around |
| vibrato_depth | 0 | semitones | wobble amount: nervous, ghostly, old |
| vibrato_speed | 0 | Hz | wobble rate |
| arp_semitones | 0 | semitones | two-note jump: 7 = coin/confirm, 12 = octave, −1 = sour |
| arp_time | 0 (off) | s | when the jump happens |
| retrigger | 0 (off) | s | restarts slide/arp: trills, stutter, alarms |
| lowpass | 1 (off) | 0–1 | smaller = muffled, warm, far away |
| highpass | 0 (off) | 0–1 | larger = thin, tinny, clicky |
| bits | 16 (clean) | 1–16 | fewer = crunchy; 4 is NES volume steps |
| downsample | 1 (off) | 1–16 | holds samples: gritty, aliased, "broken hardware" |
| volume | 0.5 | 0–1 | |
| seed | 1 | integer | which noise pattern (noise waves) |

`duration = max(attack, 0.0005) + max(hold, 0) + max(release, 0.001)`.
`transposed(s)` multiplies `freq` by `2^(s/12)` and copies the rest.

## Waves

`phase` runs over [0, 1). Each wave is a value in [-1, 1]:

| Wave | Value | Character |
|---|---|---|
| Square | `phase < duty ? 1 : -1`, with duty = `clamp(duty + duty_sweep × t, 0.05, 0.95)` | NES pulse channels: buzzy, the "chiptune" sound |
| Triangle | `4 × |phase − 0.5| − 1` | NES bass channel: soft, flute-like |
| Saw | `2 × phase − 1` | bright and harsh: brass, growl |
| Sine | `sin(2π × phase)` | pure: bubbles, beeps, Game Boy-ish softness |
| Noise | 15-bit LFSR, feedback bit = bit0 XOR bit1 | hiss: hits, steps, typewriter, explosions |
| MetallicNoise | 15-bit LFSR, feedback bit = bit0 XOR bit6 | NES "short mode": a short loop gives a pitched, metallic, robotic buzz |

LFSR (both noise waves):
- starts at `max(1, seed AND 0x7fff)`
- clocked `8 × f` times per second, by its own accumulator `noise_phase += 8f / rate`, with one clock per wrap past 1
- each clock: `bit = (r XOR (r >> tap)) AND 1`; `r = (r >> 1) OR (bit << 14)`
- output: `r AND 1 ? 1 : -1`

## Rendering (`render(params) -> samples`)

```
rate = 44100
n = round(duration × rate) + 1                        # last sample sits at t = duration
phase = noise_phase = low = high_low = held = 0
levels = 2^(clamp(bits, 1, 16) − 1)
for i in 0 .. n-1:
    t = i / rate
    local = retrigger > 0 ? t mod retrigger : t
    octaves = slide × local + 0.5 × slide_accel × local²
    semis   = vibrato_depth × sin(2π × vibrato_speed × t)
            + (arp_time > 0 and local >= arp_time ? arp_semitones : 0)
    f = clamp(freq × 2^(octaves + semis / 12), 1, rate / 2)
    phase = fract(phase + f / rate)
    x = wave(phase)                                    # table above
    low      += clamp(lowpass, 0, 1)  × (x − low)        # one-pole low-pass
    high_low += clamp(highpass, 0, 1) × (low − high_low)
    x = low − high_low                                   # high-pass = signal minus its low-pass
    if i mod max(downsample, 1) == 0: held = x
    e = (i == n − 1) ? 0 : envelope(t)
    x = held × e × volume
    x = round(x × levels) / levels                     # bit crush
    output clamp(x, −1, 1)
```

The envelope with `a`, `r` at their minimums and `h = max(hold, 0)`:

```
t < a:          t / a
t < a + h:      1 + punch × (1 − (t − a) / h)
otherwise:      max(0, 1 − (t − a − h) / r)
```

The first and last samples are always exactly 0, so there are no clicks.
Output is deterministic: the same params always give the same samples.

## Brightness (harshness measure)

`brightness(samples)` estimates the share of energy above `BRIGHT_HZ = 2000`,
using a one-pole high-pass:

```
a = exp(−2π × 2000 / rate); y = prev = 0
for x in samples: y = a × (y + x − prev); prev = x; high += y²; total += x²
brightness = total > 0 ? min(1, high / total) : 0
```

Pure sines measure about 0.05 at 440 Hz and 0.6 at 4 kHz. A square is
brighter than a sine of the same pitch.

## Making sounds gentle

These are the targets the `sounds` presets are tested against
(`src/dev/scenes/sound_presets.rs`), drawn from UI sound-design guidance:

| Target | Value | Why |
|---|---|---|
| Peak | ≤ 0.4 | UI and typing sounds sit well under everything else; a blip per letter adds up |
| Brightness | ≤ 8% | the 2–5 kHz region is where clicks and buzzes turn harsh |
| Attack | ≥ 2 ms | an instant attack is a click across all frequencies, whatever the wave |
| Pitch | ~250–900 Hz | deep bass turns to mud on laptop and phone speakers; very high pitch is piercing |
| Wave | sine/triangle, or square/saw/noise with lowpass ≤ ~0.25 | edges carry the harsh harmonics |
| Length (typing) | 30–100 ms | long enough to be round, short enough not to pile up |

Measured finding: very short noise clicks can be dark (low brightness) yet
still harsh, because they are loud and start instantly. Peak and attack matter
as much as tone.

## WAV and playback

`wav_bytes`: a 44-byte RIFF header, then 16-bit PCM mono little-endian
samples, each `round(clamp(s, −1, 1) × 32767)`. Header fields: `"RIFF"`,
`36 + data_len`, `"WAVE"`, `"fmt "`, 16, format 1, channels 1, rate,
`rate × 2`, block 2, bits 16, `"data"`, `data_len`.

`load(samples)` hands the WAV to the engine's sound loader. Desktop loads are
synchronous; a wasm port must await the load instead.

`audio::play(sound, volume)` plays once, overlapping earlier plays of the same
sound. `audio::stop(sound)` stops all of its plays. `audio::set_muted(true)`
silences `play` globally; the probe uses it.

`audio::load_bytes(bytes)` loads a WAV or OGG file (macroquad's decoder has no
MP3; MP3 sources are converted to WAV first) synchronously, like `load`.

`audio::repitch_wav(bytes, factor)` returns a WAV with the same samples but the `fmt ` chunk's sample rate and byte rate × `factor` (rounded, ≥ 1). Playback is then `factor` × speed: 0.5 is an octave lower and twice as long. Without a `fmt ` chunk, the bytes come back unchanged.

**Music.** `Music::new(sound, volume)` is a looping track:
- `play()` restarts it, looped, at `volume`. While muted it does nothing.
- `stop()` stops it.
- `set_volume(v)` clamps `v` to 0..1 and applies it at once if playing.
- **Dropping a `Music` stops it**, so a screen's music ends when the screen is replaced.

## Test vectors

- Default params with `hold 0.1`: `n = round(0.1225 × 44100) + 1`, and the first and last samples are 0.
- Square, `duty 0.5`, `freq 440`, hold 1 s: 870–890 zero crossings. Transposed +12: 1750–1770.
- Every wave with `punch 2`, `volume 1`, `slide 3`: all samples finite and within [-1, 1], peak > 0.1, last sample 0.
- `bits 4`: at most 17 distinct levels (−8/8 … 8/8).
- Envelope `a = h = r = 0.1`, `punch 1`: e(0) = 0, e(0.05) = 0.5, e(0.1) = 2, e(0.25) = 0.5, e(0.3) = 0.
- Noise: the same seed gives identical output; seeds 1 and 99 differ.
- Brightness: sine at 440 Hz < 0.1; sine at 4 kHz > 0.5; square at 440 Hz > sine at 440 Hz; silence = 0.


## Battle sounds (`src/ui/battle_sounds.rs`, placeholders)
Each sound is a sum of synth layers, rendered separately, added sample by sample (the shorter layer padded with 0) and clipped to [-1, 1].
- **Hit** (a punch):
  - Sine 150 Hz: attack 0.002, hold 0.07, release 0.38, punch 1, slide −1.6 oct/s, volume 0.6
  - plus Noise 1400: attack 0.002, hold 0.04, release 0.22, punch 1, slide −2, lowpass 0.3, volume 0.35
  - longer since T031
- **Dust** (an enemy turning to dust):
  - Noise 3000: attack 0.04, hold 0.45, release 0.8, slide −1.2, lowpass 0.18, downsample 2, volume 0.4
  - plus Noise 600: attack 0.01, hold 0.25, release 0.5, retrigger 0.07, slide −4, lowpass 0.12, volume 0.2, seed 7
- **Heal:** none yet (the user will provide one).

## Music that speeds up (`engine::audio::TempoMusic`)
- **Input:** a 16-bit PCM WAV (`wav_pcm16`). Any other format plays at speed 1 only.
- **Seam smoothing** (`seam_smooth`, once, at load): per channel, `gap = first − last`. Each of the last 256 frames (k = 0..255) gets `gap·(k+1)/257` added, so the end runs into the start without a click. The rest is untouched.
- **Each speed** `s` is rounded to 0.01. The track is resampled (`loop_at_speed`) to `round(frames / s)` frames at the original rate: output frame i reads position `i·frames/out_frames` with linear interpolation between floor and floor+1, where the next index wraps to 0. It is then written as a 16-bit WAV (`pcm16_wav`) and loaded. Faster also means higher, like tape. Because the rate stays 44.1 kHz, the audio backend doesn't resample it (its own resampler is nearest-neighbour and gritty).
- **Loading:** a speed is loaded when it's first set as the target, not at the seam, and is cached.
- **Playing:** it loops sample-accurately in the backend. The next seam is tracked as `get_time()` at start plus the loop length. On the first frame where `now + dt/2 ≥ seam`:
  - if the target speed differs, the new copy starts, then the old copy stops (no gap), and `seam = max(now, seam) + new loop length`
  - otherwise `seam += loop length`
- Respects the global mute. Dropping it stops it.

## Patched audio backend (`vendor/quad-snd`)
- **What:** quad-snd 0.2.8, copied into `vendor/quad-snd` and used through `[patch.crates-io]` in `Cargo.toml`.
- **The bug** (T037): upstream's mixer (`fill_audio_buffer`) wrote a looped sound's restart at the *start* of the output buffer. So at each wrap, the loop's head was mixed over its tail and the rest of the buffer was silent: a short warp at every loop.
- **The fix:** an `offset` keeps writing where the tail ended.
- **Test:** `looped_sound_wraps_mid_buffer` checks 6 samples looped through 10-sample buffers come out as 1–6,1–4 then 5,6,1–6,1,2. The crate's own tests don't build on macOS, so run it with `RUSTFLAGS="--cap-lints warn" cargo test -p quad-snd --lib sunvlicker` in a separate target dir.
- **Port note:** any engine must loop sample-accurately across buffer boundaries.
