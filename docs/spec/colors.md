# Colors

Shared colors (`src/ui/colors.rs`).

| Name | Hex | Use |
|---|---|---|
| `OFF_WHITE` | e2eef8 | **The game's white** (user's pick, T021). Every "white" in the UI uses it: text box text and border, menu text, border and selected text, greyed text (`OFF_WHITE` at alpha 0.35), the title. |

Pure white (ffffff) is used only as a neutral tint when drawing textures (it
leaves their colors unchanged), never as a visible color.

The backdrop palettes (backdrop.md) keep their own hex lists; `Frost` uses
`OFF_WHITE` as its light color.

Test: `OFF_WHITE` rounds back to e2eef8.

## Number colors (T040)
- `DAMAGE_RED` c8443c (an off red): damage numbers.
- `HEAL_GREEN` 3cff64 (a bright green): healing numbers.
- `colors::hex(0xRRGGBB)` builds an opaque color.
- `TIMING_RED` e02c2c and `TIMING_ORANGE` f0902c: the attack bar's sliver and zone.
