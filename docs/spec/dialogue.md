# Dialogue

An ordered chain of text boxes (text_box.md), shown one at a time. Each box is
typed out, then the player presses **next** to move on.

## Input

Input arrives as actions, not keys, so the same code runs from the keyboard or
from a script (scenes-and-tools.md, probe):

| Action | Keyboard | Meaning |
|---|---|---|
| `advance` | Space, Enter **or** Z, pressed this frame (not held) | "next" button |

The full action list (back, arrows) is in menu.md.

## State

```
boxes:        list of text boxes (each laid out when created)
current:      index of the box on screen; == len(boxes) means finished
timer:        seconds since the last character appeared
step_seconds: seconds per character, default 2/60 ≈ 0.0333 (one letter every 2 frames at 60 fps)
voice:        optional typing voice (below); none = silent
```

## Operations

```
update(dt):
    timer += dt
    while timer >= step_seconds:
        timer -= step_seconds
        if current < len(boxes):
            r = boxes[current].step()          # the revealed char, or none if the page is done
            if r and voice: voice.reveal(r)
```
- Typing speed depends only on time, not on frame rate, so it's the same at
  30, 60 and 120 fps. A long frame types several characters at once.
- The timer keeps running when the page is fully shown. It's reset by advance
  and restart.

```
advance():                       # the "next" button
    if finished: do nothing
    b = boxes[current]
    if not b.is_done(): b.show_all(); return      # 1st press: finish typing
    if not b.next_page(): current += 1            # 2nd press: next page, else next box
    timer = 0; voice.reset() if voice

show_all():   finish the current page (if not finished)
is_finished(): current >= len(boxes)
restart():    every box reset(); current = 0; timer = 0; voice.reset() if voice
page_done():  current page fully shown, or finished
jump_to(i):   restart(); current = min(i, len(boxes) - 1)   (0 if there are no boxes)
draw():       draw boxes[current] if not finished
```

State machine for one press of **next**:

```
typing ──next──► page shown ──next──► next page of the same box (typing)
                          └──────────► first page of the next box (typing)
                          └──────────► finished (after the last page of the last box)
```

**Scene convention:** when a press of next finishes the dialogue, the scene
immediately calls `restart()`, so the chain loops back to box 1 with its text
hidden.

## Rules (`check()`)

All rules of every box, each message prefixed `box N: ` (N from 1), plus
`current <= len(boxes)`.

## Voice (typing sound, `ui/voice`)

A **voice** plays a short synth sound (synth.md) for revealed letters, like the
per-letter blips in Undertale or Animal Crossing.

`TextBox.step()` returns `Revealed { c, index, total }`: the character just
shown, its 0-based index on the page (line breaks not counted), and the page's
character count. It returns none when the page is already fully shown.

### Levers (`VoiceParams`)

| Lever | Default | Meaning |
|---|---|---|
| sound | `SoundParams::default()` | The blip at base pitch (synth.md) |
| every_n | 1 | Blip on every Nth *counted* letter |
| skip_punctuation | true | ASCII punctuation is silent and not counted (whitespace always is) |
| pitch | Fixed | Fixed, Random, PerLetter, Rise, Fall |
| range | 0 | Pitches within ± this many semitones (max 12) |
| pentatonic | false | Only offsets whose `rem_euclid(12)` ∈ {0, 2, 4, 7, 9} |
| cut_previous | false | Stop the last blip before playing the next |
| volume | 1.0 | Playback volume |

### Picking (`Picker.pick(params, revealed) -> semitone offset or none`)

```
state: counted = 0, rng = max(1, sound.seed)          # reset(): counted = 0 (rng keeps going)

if c is whitespace, or (skip_punctuation and c is ASCII punctuation): none
counted += 1
if (counted - 1) mod max(1, every_n) != 0: none        # first counted letter always blips
notes = [s for s in -range..=range if not pentatonic or s.rem_euclid(12) in {0,2,4,7,9}]
                                                       # low to high; always contains 0
Fixed:     0
Random:    notes[xorshift32() mod len(notes)]          # x ^= x<<13; x ^= x>>17; x ^= x<<5
PerLetter: notes[hash(lowercase(c)) mod len(notes)]    # hash = (code point × 2654435761 mod 2^32) >> 16
Rise:      notes[round(index / (max(total, 2) - 1) × (len(notes) - 1))]
Fall:      notes reversed, same index
```

`reset()` is called on every advance (new page or box) and on restart.

### Playing

`Sound`s can't be re-pitched when played, so `Voice::new` pre-renders one sound
per semitone `s` in `-range..=range` from `sound.transposed(s)`, where
`freq × 2^(s/12)`. `reveal(r)` plays `sounds[offset + range]` at `volume`, after
stopping the previous one if `cut_previous`. Rebuild the voice whenever its
levers change.

Test vectors (default levers unless noted):

| Levers | Text | Offsets |
|---|---|---|
| default | `a b!` | 0, –, 0, – |
| skip_punctuation false | `a b!` | 0, –, 0, 0 |
| every_n 2 | `ab cd` | 0, –, –, 0, – |
| Rise, range 3 | `abcdefg` | -3, -2, -1, 0, 1, 2, 3 |
| notes(3, pentatonic) | | [-3, 0, 2] |
