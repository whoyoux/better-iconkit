# Better IconKit

Helps coding agents draw icons that look good: one icon, a matching family, or a
long list of them.

The agent draws. Better IconKit gives it a finished style to draw in, shows it the
result at real sizes, and points out what is wrong until the icon holds up.

<img src="assets/graphite.png" width="640" alt="Five icons in one style: two windows, a chart line, a folder, a drink can and a camera frame">

**Status:** early. It works from source, there is no release yet. In
[blind tests](docs/BLIND-TESTS.md) against the same model without it, it won 4, 4, 7 and
7 of 10 pairs. The goal is 8. See the
[plan](docs/PLAN.md) and the [research behind the rules](docs/RESEARCH.md).

## Try it

You need [Rust](https://rustup.rs).

```
cargo install --git https://github.com/whoyoux/better-iconkit
```

Then copy [skills/better-iconkit](skills/better-iconkit) to the skills folder of your
agent, such as `~/.claude/skills`, and ask for an icon.

| Command | What it does |
| --- | --- |
| `init` | Starts a style from a background and an accent, or from an existing icon |
| `show` | Tells the agent the rules, the paints and which icons are approved |
| `preview` | Puts sketches on one picture: real sizes, outline, dark and tinted |
| `check` | Lists what must be fixed and what to think about |
| `approve` | Saves the sketch the user picked |
| `render` | Saves one PNG or SVG |
| `export` | Saves every file an app or a website needs: `.icon` for iPhone, iPad and Mac with all themes, `.icns`, `.ico`, favicons, Android |

## What it will not do

- It does not generate images and needs no API key.
- It makes no network requests at all. No analytics, no accounts, no update check.
  The build fails if network code gets in.

## License

[MIT](LICENSE). The labels use [Inter](https://github.com/rsms/inter), under the
[Open Font License](fonts/OFL.txt).
