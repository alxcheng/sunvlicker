# Credits

Every outside work the game uses is credited in two places that must match:
- `CREDITS.md`: the full record (source URL, author, license URL, changes, files)
- `src/game/credits.rs`: `CREDITS`, which the in-game credits screen reads

A test (`every_credit_is_complete_and_listed_in_credits_md`) checks that every entry has all fields filled and that its author and source appear in `CREDITS.md`.

**Rule:** add the credit the moment an asset arrives, before it's used. Downloaded packs that ship nothing are listed only in `CREDITS.md` ("Downloaded, not used yet").

```
Credit { role, title, author, license, source, file }
```

**Current entries:**

| role | title | author | license | source |
|---|---|---|---|---|
| Music | ambient | Treethletress999 | CC BY 4.0 | freesound.org/s/683404 |
| Battle music | 136 BPM Industrial Ambient Loop #13985 | looplicator | CC BY 4.0 | freesound.org/s/808988 |
| Ambience | ambient01_office | AniCator | CC BY 4.0 | freesound.org/s/25450 |
| Effects | Free Effect Bullet Impact Explosion 32x32 | bdragon1727 | Free for non-commercial use; commercial use needs a contribution | bdragon1727.itch.io/free-effect-bullet-impact-explosion-32x32 |
| Enemy art | Takiyasha the Witch and the Skeleton Spectre (c. 1844) | Utagawa Kuniyoshi | Public domain | woodblock triptych; copy supplied by the developer |
| Enemy art | Leonard, Dictionnaire Infernal (1863) | Louis Le Breton (drawing), Jarrault (engraving) | Public domain | Collin de Plancy, Dictionnaire Infernal (1863); copy supplied by the developer |
| Enemy art | Death miniature, illuminated manuscript | Unknown illuminator | Unconfirmed (likely public domain) | to be confirmed |
| Enemy art | Blue oni painting | Unknown artist | Unconfirmed | to be confirmed |
| Enemy art | Black tiger painting | Unknown artist | Unconfirmed | to be confirmed |
| Enemy art | Chinese dragon print | Unknown artist | Unconfirmed | to be confirmed |
| Map art | Horror House Tileset | Asset Bakery | Free; modified versions marked as modified | assetbakery.itch.io/horror-house-tileset |
| Walker | Character Templates Pack 4.1 (original character template) | Eris Esra | Free in games; credit appreciated | erisesra.itch.io/character-templates-pack |
| Map art | GameBoy Assets and Sprites v1.2 | MaterialFuture | Free to use | materialfuture.itch.io/gameboy-assets |
| Map art | 16x16 Outdoors Tileset | Alex's Assets | CC0 | alexs-assets.itch.io/16x16-outdoors-tileset |
| Map art | Azul | Adam Saltsman | Public domain | adamatomic.itch.io/azul |
| Map art | GB Studio 7-11 Tileset | Reakain | Free, may modify; no redistribution | reakain.itch.io/gb-studio-7-11-tileset |
| Font | ProggyClean | Tristan Grimmer | MIT | github.com/bluescan/proggyfonts |

## Lines (`credits::lines()`)

For each credit, in order, with an empty line between credits:
1. `role`
2. `"{title} by {author}"`
3. `"{license}  {source}"` (two spaces)

`n` credits give `4n − 1` lines.

## Credits panel (title screen)

The panel replaces the menu while it's open.
- **Style:** it uses the menu's style. Lines are in capitals when the menu is. `edge = border_width + 2·padding`.
- **Pages:** it holds no more than fits under the title (`credits_top = title bottom + 16`, bottom margin 16):
  - each line of `credits::lines()` is word-wrapped to `800 − 32 − 2·edge`
  - whole credits are packed into pages, with a blank line between them
  - each page has room for `floor((600 − 16 − credits_top − 2·edge)/lh) − 2` lines
  - with more than one page, every page ends with a blank line and "N/M"
- **Size and position:** `w = ceil(widest line + 2·edge)`, `h = ceil(lines·lh + 2·edge)`. It's centered on the menu frame's center, then clamped to stay 16 px inside the screen and under the title. Each line is centered.
- **Look:** the fill is the menu background, the border is the menu border, and the text is the menu text color.

**Input:**
- Confirm goes to the next page (Confirm blip). On the last page it closes.
- Back closes (Back blip).
- Left/Right turn pages (Move blip).
- Opening always starts at page 1.

## Title theme

`game::music::TITLE_THEME_WAV`:
- "ambient" by Treethletress999
- converted from the original MP3 to WAV with `afconvert -f WAVE -d LEI16` (16 kHz mono, 84.1 s)

The title screen loops it as `Music` at volume 0.5, starting when the screen is built. It stops when the screen is left.

## Title ambience

`game::music::TITLE_AMBIENCE_WAV`:
- "ambient01_office.wav" by AniCator
- the file is unchanged (44.1 kHz stereo, 11.49 s, a seamless loop)
- it's played at **half speed**: `audio::repitch_wav(bytes, 0.5)` halves the header's sample rate and byte rate. That's an octave lower and 22.99 s per loop.

It loops as a second `Music` at volume 0.35, starting together with the theme, and stops with it.
