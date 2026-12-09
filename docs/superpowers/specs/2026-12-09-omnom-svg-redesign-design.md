# Om Nom sprite redesign from user SVG

Date: 2026-12-09
Status: awaiting approval
Scope: small change, one module (rust/app/src/sprite.rs, Om Nom branch only). Clawd untouched.

## Intent
User supplied a hand-made SVG (400x400) as the exact target look and asked to redraw Om Nom from it. Previous iterations (horns, two square teeth, ellipse body) were rejected as not resembling canonical Om Nom.

## Design (from the supplied SVG, element by element)
- One single closed path: antenna bean tip + squat body + two front feet bumps in the bottom outline. No glued-on parts.
- Two hind paws as separate paths at the lower sides with fold arcs; body sits between/above them.
- Eyes: one merged white path (bulging, center dip top and bottom), no double stroke at junction. Pupils small ellipses shifted toward center (slight cross-eye), small highlights.
- Mouth: wide smile path filled dark red-brown #591512, clipped inner shadow, pink tongue along the bottom, 4 white rounded triangular teeth at the sides (2 upper slanting down-in, 2 lower slanting up-in), dimple arcs at corners.
- Thick dark-green outline (#1e3b07) around the whole silhouette; light-green cheek highlights inside.
- Colors: body green derived from palette body_color (mix for light cheek/antenna highlight) so palette switching keeps working; mouth/teeth/tongue/pupil colors fixed as in the SVG.

## Compatibility with existing animation system
- Eye expressions (open/blink/happy/sleep/dizzy/angry/surprised) map onto the merged eye shape: closed states draw arcs/lines inside the merged outline instead of separate eye ellipses.
- Squash (-1/0/1): vertical scale of body path control points around the bottom edge, feet bumps stay planted.
- Legs states: walk alternates front feet bump depth; dangle/tuck shift hind paws vertically; sleep tuck keeps paws folded.
- Mouth variants chew/yawn adapt to the new mouth path (chew = smaller closed smile with candy bulge; yawn = wider open).
- Quirk (horn/leaf twitch) now offsets the antenna tip control points inside the single body path.
- Blush remains ignored for Om Nom as before; accessories unchanged.

## Constraints
- tiny-skia PathBuilder cubic segments only (existing helpers); no new dependencies.
- Keep sprite canvas 18x13 units; scale SVG coordinates (400x400) into it.
- Tests: existing sprite tests must pass; add a test that the new frame renders non-empty for every eye state and mouth variant at units 1..3.
- Verify by screenshot against the supplied SVG (side-by-side in browser if needed).

## Approval
User approval of this doc = implement exactly the supplied SVG look. Deviations only where the expression system forces mapping choices (above).
