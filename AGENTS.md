# Better IconKit: rules for agents

- Read [docs/PLAN.md](docs/PLAN.md) first. Take the first unchecked task.
- The tool never draws an icon by itself. The agent that uses it draws.
- No network code, telemetry or auto-update in the program. Only the installer
  downloads anything.
- Nothing specific to one person's apps in the code. `examples/` is test data.
- Do not commit other companies' icons. Statistics about them are fine.
- The owner decides what looks good. Passing `check` is not proof of beauty.
