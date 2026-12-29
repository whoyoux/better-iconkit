# What makes an icon good

Checked on 2026-12-29. These notes are where the rules in [PLAN.md](PLAN.md) come from.

## Icons that people use now

Measured on 323 app icons from the App Store charts: the top 100 free and top 100
paid lists in Poland and the US, games not included. The icons are not stored here.

| | Free charts (162) | Paid charts (161) |
| --- | --- | --- |
| Main colours, median | 3 | 4 |
| Icons with at most 3 main colours | 67% | 43% |
| Canvas covered by the drawing, median | 21% | 23% |
| Lowest tenth covers at most | 8% | 11% |
| Even background, flat or a soft gradient | 81% | 70% |

A main colour takes up more than 3% of the icon. These are rough measurements by a
script, so they set warnings, not hard limits.

By eye:

- About a quarter of the Polish free chart is just the company's name. That works
  for a brand people already know, not for a new app.
- The paid chart has more small, independent apps. Most of them show one concrete
  object: a film roll, a printer, a checkmark in a box.

## Icons the owner likes

Revolut, mObywatel, XTB, Instagram, X and Slack. All six have one sign, a plain
background and strong contrast. Five of the six use 2 to 5 colours.

They are mostly flat, and still nobody would call them generic, because the shape
itself is unusual. The first test icons for this project were flat as well, but used
symbols anyone could have picked, and they looked cheap. So there are two ways that
work:

1. **Sign:** flat and simple, with a shape that belongs only to this app.
2. **Object:** a familiar thing, made special by material, light and detail.

A familiar symbol drawn flat is neither. That is the most common kind of slop.

## What others say

- **Apple** asks for one core idea, few shapes, a simple background, filled
  overlapping shapes, and text only when essential. Avoid thin lines, photos and
  copies of interface controls.
  [Human Interface Guidelines](https://developer.apple.com/design/human-interface-guidelines/app-icons)
- **Michael Flarup**, author of The App Icon Book: "Aim for one idea, not five", and
  a strong silhouette that reads at 32 px and still looks great at 1024.
  [Interview](https://mobilegamer.biz/how-to-make-an-iconic-icon/),
  [article](https://applypixels.com/blog/how-to-design-better-app-icons)
- **Studies**, read only as summaries: an experiment with 68 game icons and 569 people
  linked good looks and uniqueness to interest in the app
  ([Tampere University](https://webpages.tuni.fi/gamification/?p=1285)). Data from an
  Android store linked colour, moderate complexity and slight asymmetry to more
  downloads ([Wang and Li, 2017](https://api.crossref.org/works/10.1007%2FS10660-016-9245-4)).
- **Signs of AI:** sparkles, glowing orbs, swirls, connected dots, and violet to blue
  gradients. [Designify](https://designify.design/blog/why-do-all-ai-logos-look-the-same),
  [Foundey](https://foundey.com/blog/ai-slop-icons)

## iOS and macOS themes

- One `.icon` file covers iPhone, iPad, Mac and Apple Watch. The system shows it in
  six looks: default, dark, clear light, clear dark, tinted light and tinted dark.
- Layers must be separate, without the rounded mask, shadows or highlights. The
  system adds those. A file has at most four groups of layers.
- The file is a folder with `icon.json` and the layers, so it can be written on any
  system. Apple does not document `icon.json`. The fields come from
  [real files](https://github.com/peterpoliwoda/icon-composer-template) and a
  [description by others](https://github.com/giginet/apple-icon-composer-skill), which
  also covers what Icon Composer 2 added.
- Groups go from front to back. A value can differ by look: `dark`, or `tinted`, which
  also stands for the clear looks. The pictures from Icon Composer confirm it.
- Measured on those pictures: clear light draws black like the grey of the tile and white as
  white, evenly in between. So the lightness must be worked out for the whole drawing, not
  for each layer, and mostly bright drawings need a little more contrast.
- A simulator can only switch the wallpaper to dark from the command line, not the icons.
- Icon Composer has a command, `ictool`, that draws a file in each of the six looks. Our
  Mac check uses it, because it is the same drawing code the system has.

## Android

Layers are 108 x 108 dp, and only the middle 66 x 66 dp is safe from cropping. A
one-colour layer is needed for themed icons.
[Adaptive icons](https://developer.android.com/develop/ui/views/launch/icon_design_adaptive)

## Similar tools

- [icon-designer-skills](https://github.com/Paldom/icon-designer-skills): skills for a
  single app icon. Not meant for matching sets, gradients or layered iOS icons.
- [better-icons](https://github.com/better-auth/better-icons): finds existing icons.
  It does not help to draw new ones.
