# Design pipeline (interface work)

How every design or interface thread in this project builds the screen. Single source of truth:
the build rule in `CLAUDE.md`, the roadmap and the working preferences link here.

## The rules that never change

- **Admino picks the look.** Show options (21st.dev components, themes, templates) and let him
  choose; never pick the visual style for him.
- **Layout from a reference, look from the picks.** If the project has a layout mockup, copy its
  layout and structure only — never its colours, fonts or effects.
- **Smallest code that works** (ponytail), on every change.

## The stack

| Tool | What it is | Its job here | How it's wired |
| --- | --- | --- | --- |
| [21st.dev](https://21st.dev) | A catalog of React/shadcn components, themes and templates, reached through the 21st connector and the `21st-ui` skill | Where Admino picks the look. Threads read the picks and take structure from them | Connector on the claude.ai account (cloud threads have it). On a local Claude Code: `npx @21st-dev/cli@latest init --client claude`, with a key from [21st.dev/mcp](https://21st.dev/mcp). Never commit the key |
| [Hallmark](https://github.com/nutlope/hallmark) | Claude Code plugin (a design skill) | Sets the direction, holds the quality floor (contrast, focus, reduced motion, phone layout) and lints the page in a browser | `.claude/settings.json` (`hallmark@hallmark`). Call it by name: `/hallmark:hallmark` |
| [Astryx](https://github.com/meta/astryx) | An open-source design system: React components (`@astryxdesign/core`), themes, a CLI, plus a small Claude Code plugin that points agents at the CLI | The building blocks: windows, menus, tabs, buttons, dialogs. Themed with CSS variables to match the picked look | `.claude/settings.json` (`astryx@astryx`). The npm packages go in when the app is created |
| [hairline](https://github.com/lucasmarkes/hairline) | An npm library of line figures that react to the pointer (not a plugin) | Icons and small figures | `npm i @lucasmarkes/hairline` when the app is created; React import from `@lucasmarkes/hairline/react` |
| [unslop](https://github.com/heydamir/unslop) | Claude Code plugin (a design-review skill) | The last pass: finds AI-looking tells and fixes them screen by screen | `.claude/settings.json` (`unslop@heydamir`). Call `/unslop:unslop` |
| ponytail | Claude Code plugin, enabled on the project | Smallest code that fully works, on every change | Already enabled |

All are free. Hallmark can use a paid Together AI key for picture comps; leave it unset. 21st is
on the free tier: unlimited search and free themes, but only **2 component code fetches a day**,
so fetch only the picks.

## How a design thread runs

1. **Start from Admino's 21st.dev list.** He gives you a 21st.dev bookmark list with the
   components, theme and templates the screen needs. Read it with the 21st connector
   (`list_bookmark_lists`, then `get_bookmark_list`) and build the whole screen from it, start to
   finish. Stop to ask only when the list is missing something a screen needs; then show options
   for that one gap with `search_picker`. Never pick the overall look yourself.
2. **Lay out from the reference**, if the project has one. Otherwise agree the layout first.
3. **Build with Astryx**, themed from the picked 21st theme. Fetch picked component code with
   `get_component` and adapt it to the theme; take structure, not someone else's colours.
4. **Icons from hairline.**
5. **Check with Hallmark** (its floor and `sloplint`), then **review with unslop**.
6. Functional text at least 11px. Wire the screen to the real project, not around any safety check.

## Where the look is stored

Keep the look in one themeable place (e.g. an Astryx theme file built with
`npx astryx theme build`), never scattered in page code. The app itself (framework, folder,
run commands) is written up here once it exists.
