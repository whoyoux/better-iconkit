---
name: better-iconkit
description: Draw icons that look designed, not generated. Use for any app icon, logo mark, favicon, menu bar or website icon, for a matching icon family, and for judging or improving an existing icon. Uses the better-iconkit command to show and check drawings.
---

# Better IconKit

You draw the icon as SVG. The `better-iconkit` program adds a finished style around your
drawing, shows it at real sizes and lists what is wrong. It cannot draw or judge beauty.
That part is yours, so look at every picture it makes.

Before anything else, open [examples.png](examples.png). That is the bar: one big thing,
known at a glance, few shapes, clean edges, soft light. Take the level from it, not the
subjects or the colours.

## 1. Know the app

Read the README, the site or the code. If a short description is all there is, start
from that. Finish this sentence: "People open it when they
want to ___." Note colours the app already uses. Ask the user only if none of this tells
you what the app does.

Run `better-iconkit show`. If a style exists, use it as it is, open the picture of the
approved icons, and skip step 3.

## 2. Find the thing

Pick **one real thing** that people see or hold when they do what the app is for. Show it
as it is in the world, at the moment that matters to this app: dough that has risen over
the rim, a pen halfway through a signature, a wave about to break.

- **Never build one thing out of another.** No bird with a leaf for a wing, no sun that is
  a clock, no page that ends in a pen nib, no phone wearing a mask. It feels clever while
  drawing and looks wrong to everyone else. If you could not photograph it, drop it.
- Two things are fine only when they touch in real life, like a pen and paper. One of
  them is clearly the main one.
- The app's name is not the idea. Draw what the app does, not a pun on what it is called.
- Leave out the worn-out: sparkles, orbs, brains, robots, light bulbs, gears, rockets,
  shields, connected dots, a letter in a box.
- When two ideas are equally clear, take the one with the simpler outline.

Choose three different things for three sketches. Test each by saying it out loud: "It is
a ___, because the app ___." If you need a second sentence, choose another.

## 3. Choose the style

- **object**: a familiar thing with light and material. The normal choice.
- **sign**: a flat mark. Only when you have a shape that is unusual on its own. A common
  symbol drawn flat is what makes an icon look cheap.

Colours should be clear and alive, never dusty or brownish. Take the background from the
app's world and give it a strong, clean colour, or go dark or white and let the thing
carry the colour. The thing must stand out from it at a glance.

```
better-iconkit init --kind object --tile "#0b8f6a" --accent "#ffd23f"
```

Two colours joined by a comma set top and bottom: `--tile "#12b886,#087f5b"`. The command
makes `icon-kit/` and prints the paints and an empty drawing.

Real things have their own colours. Add them to `colors` in `style.json` under any name,
such as `"crust": ["#f0c27a", "#cf8f3c"]`, and use `var(--crust)`. Aim for one main
colour, one accent and at most two more.

Apps that do not belong together get a folder each: `init some-app …`, then
`--kit some-app`.

The soft light on the background is `tile.glow` in `style.json`, from 0 (none) to 1.

## 4. Draw it big and simple

Save the three as `icon-kit/sketches/<app>-a.svg`, `-b`, `-c`, with what it shows in
`<title>`.

- **Outline first.** The solid black shape alone should tell what it is.
- **True proportions.** Write down width to height, and where the parts begin and end,
  before any coordinates.
- **Big.** The thing fills 60% to 80% of the tile in its longer direction. Small and
  careful always loses to big and bold.
- **Two to five main shapes.** Then at most two small details. Light and shade
  do not count.
- **One view for all parts.** From the front is safest. A slight tilt adds life to flat
  things such as paper, cards and pens.
- **Smooth curves.** The two handles at a point lie on one line. Outer corners share one
  radius, about 40 to 64.
- **Volume.** Light comes from above. Give each big shape a lighter top or left side and a
  darker underside, with `#fff` and `#000` at low `fill-opacity` or your own gradients of
  those and `var(--name-flat)`. Round things get a radial one. Thick things show an edge.
  Clips and masks are fine, blur is not.
- **Depth.** `filter="var(--shadow)"` on what lies in front, or a gap cut with a mask.
- **Letters and digits** are drawn as shapes, `<text>` is refused. Use them only when the
  app is about them, like a number lock or a translator.
- Parts that carry the idea are at least 48 thick, with gaps of at least 28.

A sign starts with a simple shape and changes one thing about it: a cut, a fold, a shared
edge. Never copy or bend an existing company's mark.

## 5. Look, name the faults, draw again

```
better-iconkit preview
better-iconkit check
```

Both take files too, also from different folders, each drawn in its own style.

Open `icon-kit/preview.png`. Preview one sketch alone to see it large: clumsy joints and
shadows only show at that size. Put it next to `examples.png` in your mind and answer for
every sketch:

1. What does a stranger see in one second? What else could it be?
2. Is anything there that does not exist in real life?
3. What is off next to the real thing: too wide, too short, a part in the wrong place?
4. Which corner, joint or gap looks clumsy?
5. What could go? Remove it and see if anything is missed.
6. Is it clear at 16 px? Are the colours alive?

Find at least two faults in each, fix them and look again, at least twice. If a sketch is
still weak after four rounds, the idea is weak: replace it.

`FIX` lines from `check` must be gone. For a `THINK` line, change the drawing or have a
reason you can tell the user.

## 6. Let the user pick

Show the preview with all three. Say in one line what each shows, name the weak side of
each, and recommend one. Change what the user asks for, then:

```
better-iconkit approve icon-kit/sketches/<app>-b.svg --as <app>
better-iconkit render icon-kit/icons/<app>.svg --out <app>.png
```

`render` also writes `.svg`, other sizes with `--size`, and `--theme dark` or `tinted`.
The empty border around the tile is what macOS expects. For a picture without it set
`tile.size` to 1.
The dark theme is a guess. If it looks wrong, set it in `style.json`:
`"dark": {"tile": ["#1c2b27", "#0b1412"], "colors": {"main": ["#f2f2f2"]}}`.
Do not approve anything the user has not seen.

## A family or a long list

- All icons share one `style.json`. To change them all, change that file. Give one icon
  its own colour in `overrides`. Ask before changing a style that has approved icons.
- Draw the first three icons, get them approved, then do the rest to match. Bring back
  single icons only when you are not sure about them.
- With more than four icons `preview` shows them all at once, small. Look for the one
  that is heavier, emptier or busier than the others, and fix that one.
