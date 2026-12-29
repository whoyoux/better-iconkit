# Better IconKit: plan

Tasks are in order. Take the first unchecked one. The reasons behind the rules are in
[RESEARCH.md](RESEARCH.md).

| Stage | Result |
| --- | --- |
| 1. Core | An agent can draw in a style, see the result and get a list of faults |
| 2. Skill | Three different sketches, honest critique, the user picks. **Blind test here** |
| 3. App export | iPhone, iPad and Mac with all themes, then Android, Windows and web |
| 4. Website icons | Small line icons that match the ones a project already has |
| 5. Many icons | Long lists and families that stay consistent |
| 6. Release | Safe install on Windows, macOS and Linux, from npm or GitHub |

Stage 2 decides the rest. If icons made with the tool do not clearly win the blind
test, fix the rules before going on.

## How it works for the user

1. The user asks an agent for an icon, for one app or for fifty.
2. The agent names one real thing to show and what it could be mistaken for.
3. It draws three sketches with different ideas, not three versions of one.
4. The tool puts them on one sheet: large, 32 px, 16 px, as a black silhouette, and
   in the dark and tinted themes.
5. The agent fixes the faults and shows the sheet. The user picks one.
6. The tool saves it as a reference for later icons and exports the files.

For a long list the user approves the first few. The rest follow them.

## Files

```
style.json        tile, light, materials, colours, gap between layers
icons/awake.svg   only the drawing, with names such as var(--accent) for colours
```

Change one value in `style.json` and every icon changes. A style can live in a project
or in one shared folder on the computer.

There are two kinds of style: **object** (a thing with light and material, like the
graphite example) and **sign** (flat, one unusual shape). Each app picks its own
background and accent, so icons made with the tool do not all look the same. A third
kind, **line**, comes with the website icons.

## What gets checked

**Faults** must be fixed: broken SVG, scripts, links to other files, live text, a
drawing cut off at the edge, too little contrast.

**Warnings** need a reason: more than 8 main colours, in a family colours that the other
icons do not have, a drawing that covers under 12%
of the canvas, detail lost at 16 px, a known cliche.

**Questions** for the agent, best answered by a second agent that does not know the
name of the app: What is it? What else could it be? Would this shape fit any other
app just as well?

## 1. Core

- [x] 1.1 Rust program that reads a style and an icon and renders PNG files
- [x] 1.2 The five icons in `examples/graphite` look the same as `assets/graphite.png`
- [x] 1.3 `preview`: one sheet with sizes, silhouette and themes
- [x] 1.4 `check`: faults and warnings, each with what to do about it
- [x] 1.5 `init`, with a new style or one taken from a picture of an icon
- [x] 1.6 Tests on Windows, macOS and Linux, and a check that blocks network libraries

## 2. Skill

- [x] 2.1 Skill with the steps above and the list of cliches
- [x] 2.2 `approve` saves the picked icon as a reference
- [x] 2.3 Blind test: 10 icons, drawn by the same model with and without the tool. The owner
      picks the better one of each pair. Goal: at least 8 of 10. It reached
      [7 of 10 twice](BLIND-TESTS.md), and the owner decided to go on

## 3. App export

- [x] 3.1 `.icon` file with separate layers, and dark, clear and tinted looks
- [x] 3.2 Compile it with Xcode on a GitHub Mac at every change, and draw all six looks with
      Apple's own program
- [ ] 3.3 Try it in one real app and look at every theme on a device. So far a small test app
      on an iPhone simulator shows the normal look
- [x] 3.4 `.icns`, `.ico`, favicon and web app icons
- [x] 3.5 Android layers, including the one-colour one

The system draws its own shadows on iOS and macOS, so the `.icon` file leaves ours out.
It will look slightly different from the PNG.

## 4. Website icons

- [ ] 4.1 Line style with a shared grid, line width and corner shape
- [ ] 4.2 Read these from the icons a project already uses, and draw only missing ones
- [ ] 4.3 Checks for uneven lines and a different visual weight

## 5. Many icons

- [ ] 5.1 A list of icons to draw that survives a stopped session
- [ ] 5.2 A sheet of the whole set, with the ones that stand out marked

## 6. Release

Two ways to get it, both with the same files built by GitHub from a version tag:

- **npm:** `npm install -g better-iconkit`, for people who have Node. One small package
  that pulls in the program for the right system. No install scripts.
- **GitHub Releases:** a file to download by hand.

- [ ] 6.1 GitHub builds the files, with checksums and proof of where they come from
- [ ] 6.2 npm packages for each system, published from GitHub with provenance
- [ ] 6.3 `setup` lists the files it will add, asks, then adds the skill. It can also
      remove them
- [ ] 6.4 Signed and notarized for macOS

Homebrew and winget can follow if people ask for them.
