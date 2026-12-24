# HIG-style design with NullUI

Based on Apple's Human Interface Guidelines. Values are logical points and are a
starting point, not an Apple specification.

## Principles

1. **Clarity**: one primary action per screen; text is always legible.
2. **Deference**: content leads, controls stay quiet.
3. **Depth**: glass for floating navigation and controls only, never for content.

## Type

| Style | Size | Weight |
|---|---|---|
| Large title | 34 | 700 |
| Title | 22 | 700 |
| Headline / button | 17 | 600 |
| Body | 17 | 400 |
| Subheadline | 15 | 400 |
| Caption (minimum 11) | 12 | 400 |

## Spacing and shape

- Spacing on a 4/8 grid; screen margin 16; between groups 24 to 32.
- Grouped cards: radius 16. Buttons: radius 12 or a capsule. Targets: 44 minimum.
- Nested radius = outer radius minus the padding.

## Colors (light / dark)

| Role | Light | Dark |
|---|---|---|
| Background | #F2F2F7 | #000000 |
| Surface | #FFFFFF | #1C1C1E |
| Label | #000000 | #FFFFFF |
| Secondary label | #636366 | #AEAEB2 |
| Filled accent (white text) | #0066D6 | #0A70EB |

Keep text contrast at least 4.5:1. Never signal state by color alone.

## Layout

- Large title, then content in grouped cards, tab bar floating at the bottom.
- Tab bar: 3 to 5 destinations for navigation, not for actions.
- Confirm destructive actions; name the action on the button ("Delete photo").

## Motion

- Short and physical (100 to 300 ms or a spring); respond on press.
- With reduced motion, drop bounces and large movement.

## Before delivering

- [ ] Light and dark screenshots checked
- [ ] Narrow (about 360 wide) and wide windows both fit
- [ ] Keyboard reaches and activates every control
- [ ] Empty, loading, error and disabled states exist where relevant
- [ ] Real copy, no placeholders
