# Better IconKit: rules for agents

- Read [docs/PLAN.md](docs/PLAN.md) first. Take the first unchecked task.
- The tool never draws an icon by itself. The agent that uses it draws.
- No network code, telemetry or auto-update in the program. `clippy.toml` and
  `deny.toml` enforce it. Do not loosen them.
- Nothing specific to one person's apps in the code. `examples/` is test data.
- Do not commit other companies' icons. Statistics about them are fine.
- The owner decides what looks good. Passing `check` is not proof of beauty.
- Before a commit: `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test`.
- Changed how icons are drawn on purpose? Look at the result, then update
  `assets/graphite.png`.
