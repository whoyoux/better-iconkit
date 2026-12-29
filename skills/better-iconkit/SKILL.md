---
name: better-iconkit
description: Draw icons that look designed, not generated. Use for any app icon, logo mark, favicon, menu bar or website icon, for a matching icon family, and for judging or improving an existing icon. Uses the better-iconkit command to show and check drawings.
---

# Better IconKit

You draw the icon as SVG. The `better-iconkit` program adds a finished style around your
drawing, shows it at real sizes and lists what is wrong. It cannot draw or judge beauty.
That part is yours, so look at every picture it makes.

Before anything else, open [examples.png](examples.png). A person picked these eight over
others. That is the bar: known at a glance, one main thing, and drawn with care, with
thickness, light, shadow and a few true details. Take the level of finish from them, not
the subjects or the colours.

## 1. Know the app

Read the README, the site or the code. If a short description is all there is, start
from that. Finish this sentence: "People open it when they want to ___." Note colours the
app already uses. Ask the user only if none of this tells you what the app does.

Run `better-iconkit show`. If a style exists, use it as it is, open the picture of the
approved icons, and skip step 3.

## 2. Find the thing

Pick **one real thing** that people see or hold when they do what the app is for. Show it
as it is in the world, at the moment that matters to this app: dough that has risen over
the rim, a pen halfway through a signature, a wave about to break.

- **Never build one thing out of another.** No bird with a leaf for a wing, no sun that is
  a clock, no page that ends in a pen nib, no phone wearing a mask. It feels clever while
  drawing and looks wrong to everyone else. If you could not photograph it, drop it.
- **One helper is welcome** when it tells what this app does with the thing: a trail
  leading to the parked car, a paid seal on the invoice, tabs sticking out of the cookbook.
  It is a real thing too, smaller, and lies on, next to or behind the main one. A plain
  car says "cars". The car with the trail says "find my car".
- The background can say something as well: a cloth, a board, a road. Keep it calm.
- Stop there. A whole scene, or a grid of little signs, is too much.
- The app's name is not the idea. Draw what the app does, not a pun on what it is called.
- Leave out the worn-out: sparkles, orbs, brains, robots, light bulbs, gears, rockets,
  shields, connected dots, a letter in a box. A star map may have its stars joined up:
  when the app is about the thing, it is not worn out.
- When two ideas are equally clear, take the one with the simpler outline.

Choose three different things for three sketches. Test each by saying it out loud: "It is
a ___, because the app ___." If you need a second sentence, choose another.

Then ask: would it fit any other app of this kind just as well? Popcorn fits every cinema
app, three people on a sofa in front of a screen fit the one that picks a film for the
family. A bike fits every bike app, a bike with its route and a pin fits the one that
records rides. If it fits them all, change the thing or add the helper.

## 3. Choose the style

- **object**: a familiar thing with light and material. The normal choice.
- **sign**: a flat mark. Only when you have a shape that is unusual on its own. A common
  symbol drawn flat is what makes an icon look cheap.

Colours should be clear and alive, never dusty. Take the background from the
app's world and give it a strong, clean colour, or go dark or white and let the thing
carry the colour. The thing must stand out from it at a glance.

```
better-iconkit init --kind object --tile "#0b8f6a" --accent "#ffd23f"
```

Two colours joined by a comma set top and bottom: `--tile "#12b886,#087f5b"`. The command
makes `icon-kit/` and prints the paints and an empty drawing.

Real things have their own colours. For one icon write them straight into the drawing, as
many shades as the light needs. Aim for two to four hues, not two to four shades. In a
family add shared colours to `colors` in `style.json` under any name, such as
`"crust": ["#f0c27a", "#cf8f3c"]`, and use `var(--crust)`.

Apps that do not belong together get a folder each: `init some-app …`, then
`--kit some-app`. `preview` and `check` also take files from different folders:
`better-iconkit preview */icons/*.svg`.

## 4. Sketch three ideas quickly

Save them as `icon-kit/sketches/<app>-a.svg`, `-b`, `-c`, with what each shows in
`<title>`. Get the shape, the colours and the main light right and leave the rest.

- **Outline first.** The solid black shape alone should tell what it is.
- **True proportions.** Write down width to height, and where the parts begin and end,
  before any coordinates.
- **Big.** The thing fills 60% to 80% of the tile in its longer direction. Hands, animals
  and people may run off the lower edge, which is better than ending in the air.
- **Alive.** A tilt of 5 to 30 degrees suits things that lie flat or move: paper, books,
  cards, cars, shoes. Things that stand, stand straight. All parts share one view.
- **Smooth curves.** The two handles at a point lie on one line.
- **Letters and digits** are drawn as shapes, `<text>` is refused. Use them only when the
  real thing has them, like a ruler or a number lock, or when the app is about them.

A sign starts with a simple shape and changes one thing about it: a cut, a fold, a shared
edge. Never copy or bend an existing company's mark.

```
better-iconkit preview
better-iconkit check
```

Open `icon-kit/preview.png` and ask of each: What does a stranger see in one second, and
what else could it be? Does anything there not exist in real life? What is off next to the
real thing? Fix that, or replace the idea.

## 5. Let the user pick

Show the preview. Say in one line what each shows, name its weak side, recommend one, and
say that the one they pick gets finished next.

Recommend the calmest one that still says what the app does, not the one with the most to
look at. It is easy to fall for the sketch that took the most work. The finish adds the
richness later, a busy outline stays busy.

## 6. Finish it

This is what sets a designed icon apart from clip art, so **spend most of your effort
here**. Flat areas of one colour are the most common reason why an icon loses. Go through
the drawing part by part:

1. **Light.** Every main part gets its own gradient of three or four stops that follows its
   form: across a tube or a book spine, radial on anything round, from corner to corner on
   a flat face. Light comes from above, slightly left. Shades shift in hue: yellow darkens
   to orange, red to wine, not to grey.
2. **Thickness.** Things have edges. Draw the side of the book, the rim of the lens, the
   sole of the shoe. `filter="var(--bevel)"` gives a part a lit upper edge and a shaded
   lower one, `filter="var(--inset)"` cuts it into what is below.
3. **Shadows.** `filter="var(--shadow)"` under the whole thing. Where one part lies on
   another, add a small, tight, soft one of your own, in a dark shade of the colour below.
4. **True details.** Three to six that the real thing has: page edges, a seam, rivets,
   wipers, a hinge, a stitched line, a folded corner, a reflection on glass. Thin is fine
   here. They reward a second look and may vanish at 16 px.
5. **Background.** Put a cloth, a board or a road in `<g id="backdrop">`. It stays behind
   the light of the tile. An icon can also be all backdrop, such as piano keys from edge to
   edge. The background light itself is `tile.glow`, from 0 to 1.
6. **Edges.** Nothing touches by accident. Parts overlap clearly or keep a clear gap.

A finished icon usually has 20 to 40 shapes and around ten gradients, while the outline
stays as simple as in the sketch.

Preview it alone to see it large, next to `examples.png`. Would it look out of place among
those eight? Name at least three things that look cheaper than there, fix them and look
again, at least three times. Check 32 px as well: the main thing must still be clear.

`FIX` lines from `check` must be gone. For a `THINK` line, change the drawing or have a
reason you can tell the user. Then show the user the finished icon, and when they agree:

```
better-iconkit approve icon-kit/sketches/<app>-b.svg --as <app>
better-iconkit export icon-kit/icons/<app>.svg --out <folder> --for apple,web
```

`export` writes what the platform needs: `apple` (an `AppIcon.icon` for Xcode 26 and newer,
with every theme), `mac` (`.icns`), `windows` (`.ico`), `web` (favicons, touch icon,
manifest) and `android`. Without `--for` it writes all five. Put the files where the project
expects them and ask before replacing an icon that is already there. For a single picture
use `render <icon> --out <app>.png`, with `--size` and `--theme dark` or `tinted`.

On iPhone and Mac every shape with `filter="var(--shadow)"` directly inside `<svg>` floats
on its own layer, up to three. The clear and tinted looks only keep light and dark, so the
main thing must differ from its details in brightness, not only in colour. The preview shows
this as "Tinted". Draw a shadow on the ground nearly black and put it in the backdrop, or it
turns into a glow on dark tiles. The dark theme is a guess. If it looks wrong, set it in `style.json`:
`"dark": {"tile": ["#1c2b27", "#0b1412"], "colors": {"main": ["#f2f2f2"]}}`.

## A family or a long list

- All icons share one `style.json`. To change them all, change that file. Give one icon
  its own colour in `overrides`. Ask before changing a style that has approved icons.
- Finish the first three icons, get them approved, then do the rest to match, with the same
  light, thickness and amount of detail. Bring back single icons only when you are not sure
  about them.
- With more than four icons `preview` shows them all at once, small. Look for the one
  that is heavier, emptier or busier than the others, and fix that one.
