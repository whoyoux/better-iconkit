---
name: better-iconkit
description: Draw icons that look designed, not generated. Use for any app icon, logo mark, favicon, menu bar or website icon, for a matching icon family, and for judging or improving an existing icon. Uses the better-iconkit command to show and check drawings.
---

# Better IconKit

You draw the icon as SVG. The `better-iconkit` program adds a finished style around your
drawing, shows it at real sizes and lists what is wrong. It cannot draw or judge beauty.
That part is yours, so look at every picture it makes.

Your first idea and your first drawing are the ones everybody gets. Plan for both to be
replaced.

## 1. Know the app

Read the README, the site or the code. Finish this sentence: "People open it when they
want to ___." Note colours the app already uses. Ask the user only if none of this tells
you what the app does.

Run `better-iconkit show`. If a style exists, use it as it is, open the picture of the
approved icons, and skip step 2.

## 2. Choose the style

Pick the kind:

- **object**: a familiar thing with light and material. Best for tools and new apps,
  because it says what the app does.
- **sign**: a flat mark. Only when you have a shape that is unusual on its own. A common
  symbol drawn flat is what makes an icon look cheap.

Pick the colours from the app's world, not from habit: a baking app has crust and flour,
a diving app has deep water. Violet to blue gradients, and orange on near-black, need a
reason. The accent must stand out from the background at a glance.

```
better-iconkit init --kind object --tile "#0f5b4a" --accent "#ffd166"
```

This makes `icon-kit/` and prints the paints and an empty drawing. Give one colour to get
a soft gradient, or two joined by a comma to set top and bottom: `--tile "#1a7a64,#0b4438"`.

The paints it makes are only a start. An object often needs its real colours: crust,
leaf, brass. Add them to `colors` in `style.json` under any name, such as
`"crust": ["#e9b872", "#c98a3e"]`, and use `var(--crust)`. Aim for one main colour, one
accent and at most two more.

Apps that do not belong together get a folder each: `init some-app …`, then
`--kit some-app`.

## 3. Find three ideas

Write down eight things people see, hold or do in the moment they need the app. Then
cross out:

- the worn-out: sparkles, orbs, swirls, brains, robots, light bulbs, gears, rockets,
  shields, connected dots, a letter in a box
- whatever would fit ten other apps just as well
- whatever needs an explanation

Improve the rest with a twist that belongs to this app only: a folder with a prompt on
it, a drink can for an app that keeps a computer awake. One thing, one twist, no scene.

Keep three that show **different things**, not three versions of one. For each, write
what it could be mistaken for, and plan the detail that prevents it.

## 4. Draw

Save each as `icon-kit/sketches/<app>-a.svg`, `-b`, `-c`, with the idea in `<title>`.

- Decide the outline first. If the solid black shape does not tell what it is, no detail
  will save it.
- Use the true proportions of the thing. Recall its width to height, and where its
  parts begin and end, as numbers, before writing coordinates.
- Build it from two to five big solid shapes. Fill 20% to 45% of the tile.
- Keep one view for all parts. Straight from the front is safest. Something round gets
  an ellipse on top and the same curve at the bottom.
- Join curves smoothly: the two handles at a point lie on one line. Give all outer
  corners the same radius, about 40 to 64, and inner corners a smaller one.
- Parts that carry the idea are at least 48 thick, with gaps of at least 28. Finer
  details are fine if the icon still works when they vanish at 32 px.
- Accent on one part, the one that carries the twist.
- Where shapes overlap, use the shadow or cut a gap with a mask. Do both nowhere.
- Shade with `#fff` and `#000` at low `fill-opacity`, with your own gradients of those
  and `var(--name-flat)`, or with a slightly darker shape on one side. Clips and masks
  are fine. Blur is not.
- One small detail is craft. Three are clutter.

For a sign, start with a simple shape and change one thing about it: cut it, fold it,
let two forms share an edge, or let the empty space form the second meaning. Use one
kind of corner everywhere.

Never copy or bend an existing company's mark.

## 5. Look, name the faults, draw again

```
better-iconkit preview
better-iconkit check
```

Open `icon-kit/preview.png` and look at it. Preview one sketch alone to see it large:
clumsy joints and shadows only show at that size. Then answer in writing for every sketch:

1. What is it at first glance? What else could it be?
2. What is wrong next to the real thing: too wide, too short, a part in the wrong place?
3. Which corner, joint or gap looks clumsy?
4. Is it still clear at 16 px and as an outline?
5. Would it fit another app just as well?

If you can start a second agent, show it only the picture from `render`, without the
name of the app, and ask what it sees. Believe the answer.

"It looks good" is not an answer. Find at least two faults in each sketch, fix them and
look again. Do this at least twice. If a sketch is still weak after four rounds, the
idea is weak: replace it.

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
