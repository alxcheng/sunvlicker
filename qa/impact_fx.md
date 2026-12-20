# QA: impact_fx (Feature)

The impact effects from bdragon1727's pack, each drawn as one flat opaque
color (white; the debug window can switch to black).

**Controls:** arrows pick an effect; confirm plays it big on the black ogre with the hit shake and punch, the way it looks in battle.

**Debug window:** impact number, fps (12), scale (4), white/black, Play.

## Check
- [ ] Do the effects read well as flat shapes? Some (spheres) become plain discs.
- [ ] Normal attacks use #42 at 12 fps, scale 3 (T038)
- [ ] Damage number (T039): digits pop up and fall one after another (once by default; "multiple hops" toggles bouncing), hold, vanish. Tune rise/hop/hops/stagger/hold/size in the debug window
- [ ] Speed (fps) and size (scale) on the enemy
- [ ] Anything to drop or keep for Specials later
- [ ] Damage number in off red (T040); is it readable on the red background?
