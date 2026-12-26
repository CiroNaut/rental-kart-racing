# Rental Kart Racing --- Project Handoff & Development Log

**Project status:** Milestone 1 nearly complete (chase-camera follow remaining)\
**Last updated:** 2026-12-25 (Claude session)\
**Primary purpose:** This file is the portable source of truth for
continuing the project across ChatGPT, Claude, or another coding
assistant.

------------------------------------------------------------------------

## 1. Instructions for any AI assistant continuing this project

You are helping the user develop a browser-based 3D indoor rental-kart
racing game. Read this entire document before recommending changes or
writing code.

### Continuity rules

1.  Treat this Markdown file as the project's current source of truth,
    but distinguish confirmed facts from plans, assumptions, and
    unverified ideas.
2.  Do not claim that code, files, commands, tests, builds, or
    deployments exist or succeeded unless the user or available tools
    have verified them.
3.  Do not silently change established project decisions. Explain
    material trade-offs and ask before changing the core architecture or
    project direction.
4.  Teach while building. Explain what each important command, file,
    dependency, and subsystem does. The user wants to learn Rust and the
    architecture, not merely receive a finished code dump.
5.  Give instructions appropriate for **Windows + VS Code +
    PowerShell**, unless the user says their environment changed.
6.  Prefer small, testable milestones. After each milestone, provide
    exact commands to run and ask for the relevant terminal output or
    observed behavior before assuming success.
7.  Keep code modular, maintainable, and suitable for gradual expansion.
    Avoid generating the entire game in one step.
8.  Be explicit about which commands run in the project root and which
    run inside a subfolder.
9.  Do not overwrite or delete user work without warning and obtaining
    permission.
10. If a dependency, API, framework feature, or tool version may have
    changed, verify it against current official documentation before
    relying on it.
11. Do not copy K1 Speed branding, logos, proprietary track designs, or
    unlicensed assets. Use it only as a broad reference for the indoor
    rental-kart experience.
12. At the end of **every substantive working session**, update this
    document and return the complete revised Markdown file to the user.

### Required handoff/update protocol

When you make progress:

-   Update **Current status**, **Decisions**, **Environment**,
    **Milestones**, and **Development log** as applicable.
-   Record exact commands run, files created/changed, dependency
    versions, test/build results, and unresolved errors.
-   Mark each item as one of:
    -   **Confirmed** --- directly verified by command output, inspected
        files, or user confirmation.
    -   **Planned** --- agreed direction not implemented yet.
    -   **Unverified** --- plausible but not checked.
    -   **Blocked** --- cannot proceed until a problem or missing detail
        is resolved.
-   Never erase useful historical entries. Add a dated development-log
    entry and update the current-state sections.
-   Return the entire updated `.md` file as an attachment or
    downloadable file, not just a summary or patch.
-   Tell the user to replace the prior copy in their shared handoff
    location with the new version. If you have permission and a
    supported Library/file tool, update the existing Library copy;
    otherwise provide the complete file for the user to import.
-   Preserve this cross-assistant protocol. ChatGPT and Claude should
    both follow it.

When starting from a handoff file returned by the other assistant,
reconcile it with the latest user-provided project files and terminal
output. If the handoff conflicts with actual code, tests, or newer user
instructions, call out the discrepancy and ask or resolve it
transparently.

------------------------------------------------------------------------

## 2. Game vision

### Working description

A browser-playable, 3D indoor electric rental-kart racing game inspired
by the general experience of commercial indoor karting facilities such
as K1 Speed.

The game should eventually feature indoor tracks with multiple
elevations, bridges, overpasses, underpasses, ramps, and tight technical
turns.

### Visual and gameplay direction

**Karts** - Low-profile electric rental-kart appearance. - Black chassis
with red bodywork as an initial visual direction. - Exposed wheels,
front/rear bumpers, steering wheel, and visible seat. - Distinctive but
fictional kart numbers and optional color variants.

**Drivers** - Visible driver seated in each kart. - Racing suits and
full-face helmets. - Distinct appearances or helmet/suit colors for
identifying opponents.

**Facility** - Large industrial warehouse interior. - Concrete floor,
guardrails, tire barriers, overhead industrial lighting. -
Spectator/viewing areas and supporting facility details as the project
matures.

**Track** - Multiple elevation levels. - Bridges and overpasses crossing
above other track sections. - Underpasses/tunnels, ramps, hairpins,
chicanes, and elevation transitions. - Track geometry and collision
geometry must account for true 3D position, not just a flat 2D map.

**Initial game style** - Arcade-oriented rental-kart handling rather
than a professional motorsport simulator. - Driving should feel
responsive and fun while retaining believable momentum, traction,
braking, and collisions.

### Inspiration and references

-   K1 Speed: https://www.k1speed.com/
-   LibreCorsa: https://librecorsa.org/
-   Eaglercraft: https://eaglercraft.com/play?version=26.3

These are references for inspiration and browser-delivered gaming. Do
not assume their internal technology is identical. Verify implementation
details from primary source repositories/documentation before using them
as architectural facts.

------------------------------------------------------------------------

## 3. Agreed technical direction

**Confirmed user preference:** Use the Rust/WebAssembly-oriented
architecture from the beginning. The user specifically wants to learn
Rust and this development architecture.

### Proposed stack

  ----------------------------------------------------------------------------
  Technology                   Intended responsibility Status
  ---------------------------- ----------------------- -----------------------
  Rust                         Vehicle simulation and  Planned
                               performance-sensitive
                               game logic

  WebAssembly                  Compile Rust code for   Planned
  (`wasm32-unknown-unknown`)   browser execution

  `wasm-bindgen`               Interoperate between    Planned
                               Rust/WASM and
                               JavaScript/TypeScript

  Three.js                     3D scene, track, kart   Planned
                               visuals, cameras,
                               lighting, rendering

  TypeScript                   Browser-side game       Planned
                               orchestration, input,
                               state, and integration

  Vite                         Local development       Planned
                               server and frontend
                               build tooling

  Web Worker                   Run physics separately  Planned
                               from the rendering/UI
                               thread when appropriate

  React                        Optional UI layer for   Deferred
                               menus/settings/HUD;
                               add only if the UI
                               needs it

  Blender                      Create or edit kart,    Planned / optional
                               driver, facility, and
                               track assets

  Git + GitHub                 Version control and     Planned
                               remote backup

  Cloudflare Pages or similar  Host the browser build  Later
  ----------------------------------------------------------------------------

**Decision (user confirmed, 2026-12-25):** Leave React out for now.
Focus learning on Rust, WebAssembly, and Three.js.

### Architectural principles

-   Three.js is a rendering library, not a complete game engine. Game
    systems such as track logic, race management, AI, and vehicle
    simulation must be implemented or integrated.
-   Rust should own the authoritative vehicle simulation once the
    Rust/WASM subsystem is introduced.
-   TypeScript should collect player input and communicate it to the
    physics subsystem, then use returned state to update Three.js
    objects.
-   Rendering and physics should be decoupled. Do not assume they must
    run at the same frequency.
-   A Web Worker is a likely approach for isolating the simulation from
    the browser UI/rendering thread, but introduce it when the first
    physics integration justifies the added complexity.
-   Keep the first implementation single-player and local. Online
    multiplayer, accounts, leaderboards, and cloud saves are future
    features, not initial requirements.
-   Use a fixed or controlled physics timestep and interpolate visual
    transforms as needed to avoid tying physics behavior to frame rate.
-   Track geometry must be represented in 3D, including elevation. A
    future track definition should support a centerline/path, width,
    elevation, banking, barriers, and collision geometry. The exact data
    model should be designed and tested rather than prematurely fixed.

### Suggested initial repository shape (not yet created)

This is a proposed starting point, not a record of existing files:

``` text
rental-kart-racing/
├─ apps/
│  └─ web/                  # Vite + TypeScript + Three.js frontend
├─ crates/
│  └─ kart-physics/         # Rust vehicle simulation compiled to WASM
├─ assets/
│  ├─ models/
│  ├─ textures/
│  └─ audio/
├─ docs/
├─ Cargo.toml               # Rust workspace manifest, if workspace is used
├─ package.json             # npm workspace/root scripts, if appropriate
├─ README.md
└─ .gitignore
```

The assistant should choose a simple, well-supported workspace
arrangement and explain it before creating the structure. Avoid
unnecessary monorepo complexity until it provides a concrete benefit.

------------------------------------------------------------------------

## 4. Development milestones

Milestones are sequential. Do not mark a milestone complete without
verification.

### Milestone 0 --- Environment and project setup

**Status: Complete (2026-12-25).**

-   [x] Confirm Node.js, npm, Rust, Cargo, and Git are installed.
-   [x] Check installed Rust compilation targets.
-   [x] Install `wasm32-unknown-unknown` if missing.
-   [x] Confirm `wasm-bindgen` tooling approach and compatible versions.
-   [x] Create project directory.
-   [x] Initialize Git and push to GitHub.
-   [x] Create minimal frontend and Rust crate.
-   [x] Add a repeatable development/build workflow.
-   [x] Confirm a minimal Rust function can be called from the browser
    through WASM.

### Milestone 1 --- First 3D indoor environment

**Status: In progress.** Camera is placed behind the kart but does not
follow it yet; that will be done with movement in Milestone 2.

-   [x] Render a Three.js scene in the browser.
-   [x] Add floor, walls, lighting, camera, and a simple test track.
-   [x] Add a temporary kart placeholder.
-   [ ] Establish a third-person chase camera.
-   [x] Verify stable browser rendering.

### Milestone 2 --- First drivable kart

-   [ ] Add keyboard input (WASD and/or arrow keys).
-   [ ] Implement acceleration, braking, steering, and reverse.
-   [ ] Add basic momentum and speed limits.
-   [ ] Connect Rust/WASM simulation output to the Three.js kart.
-   [ ] Add a speed display.
-   [ ] Test driving around a simple circuit.

### Milestone 3 --- Vehicle handling and track interaction

-   [ ] Improve traction, friction, grip, and turning response.
-   [ ] Add drift/sliding behavior appropriate for rental karts.
-   [ ] Add walls/barriers and collision response.
-   [ ] Separate physics updates from rendering as appropriate.
-   [ ] Test different surfaces only if useful to gameplay.

### Milestone 4 --- Multilevel track system

-   [ ] Define a 3D track path/centerline representation.
-   [ ] Generate road mesh and barriers from track data.
-   [ ] Support elevation changes and ramps.
-   [ ] Support bridges, overpasses, and underpasses.
-   [ ] Ensure collision geometry follows elevation.
-   [ ] Add checkpoints and a valid lap route.
-   [ ] Build a first indoor warehouse circuit.

### Milestone 5 --- Race systems

-   [ ] Start lights/countdown.
-   [ ] Lap and checkpoint tracking.
-   [ ] Race timer and position display.
-   [ ] Finish conditions and results screen.
-   [ ] Basic audio feedback.

### Milestone 6 --- Opponents and game content

-   [ ] AI drivers following a track path.
-   [ ] Opponent collision/avoidance behavior.
-   [ ] Kart and driver visual variations.
-   [ ] Additional tracks and layouts.
-   [ ] Menus, settings, and progression.
-   [ ] Optional controller support.

### Milestone 7 --- Publishing and online features

-   [ ] Production browser build and hosting.
-   [ ] Performance and compatibility testing.
-   [ ] Save settings/progress if needed.
-   [ ] Evaluate multiplayer architecture only after the local game is
    solid.
-   [ ] Consider accounts, leaderboards, and online race sessions.

------------------------------------------------------------------------

## 5. Confirmed development environment

User supplied the following PowerShell terminal output on 2026-12-25:

  Tool            Confirmed version/output
  --------------- ----------------------------------------
  Node.js         `v24.21.0`
  npm             `11.19.0`
  Rust compiler   `rustc 1.101.0 (4fe83d837 2026-12-22)`
  Cargo           `cargo 1.101.0 (6ba5b4792 2026-12-16)`
  Git             `git version 2.56.1.windows.2`

**Confirmed:** Rust is installed. The user has created a
`rental-kart-racing` folder in VS Code (user confirmation; full path and
contents not yet inspected).

**Confirmed (terminal output, 2026-12-25):** Folder path is
`C:\Users\jsian\Documents\Scripts\Website Scripts\rental-kart-racing`
(contains spaces; quote it in commands). Installed Rust targets:
`x86_64-pc-windows-msvc`, `wasm32-unknown-unknown`.

**Confirmed (2026-12-25):** `wasm-pack` (installed with
`cargo install wasm-pack --locked`), `wasm-bindgen` 0.2.131, Vite
`^8.4.5`, TypeScript `~7.1.2`. The browser showed `Rust says 2 + 3 = 5`
(user confirmation). Code inspected on GitHub at commit `073f413`.

**Build workflow:** in `apps/web`, `npm run dev` runs wasm-pack (output
in `apps/web/src/wasm`, not committed) and then Vite. Restart it after
changing Rust code. `npm run build` is defined but **unverified**.

**Confirmed (2026-12-25, commit `2eef552`):** `three` and
`@types/three` installed. `apps/web/src/main.ts` holds the renderer,
camera, lights, floor, and box kart; `src/track.ts` holds the oval road
and walls. Screenshot confirmed rendering. Unused Vite template files
removed. TypeScript check and Vite build passed in Claude's environment
(large-chunk warning only; wasm-pack step not rerun there).

`main.ts` does not currently call Rust.

**Milestone 2, step 1 done:** `crates/kart-physics/src/kart.rs` holds the
`Kart` struct and `update(throttle, steer, dt)` with 5 tests, which pass.
`lib.rs` only re-exports `Kart`; the sample `add` function is removed.
Coordinates: heading 0 faces -z, positive turns left. `Kart` is not yet
exported with `wasm_bindgen`. Tuning values are untested starting guesses.

### Next step

Milestone 2, step 2: read WASD/arrow keys in TypeScript. Step 3: export
`Kart` to JavaScript, move the placeholder with it, and follow with the camera.

------------------------------------------------------------------------

## 6. Current project decisions

  -----------------------------------------------------------------------
  Topic                               Current decision
  ----------------------------------- -----------------------------------
  Game                                3D indoor rental-kart racing

  Inspiration                         K1 Speed-style indoor rental
                                      karting; LibreCorsa as a
                                      browser-game reference

  Primary learning goal               Learn Rust and the browser/WASM
                                      game architecture while building a
                                      real game

  Architecture                        Rust + WebAssembly + Three.js +
                                      TypeScript

  Initial platform                    Browser

  Initial mode                        Single-player/local prototype

  Initial camera                      Third-person chase camera

  Initial controls                    Keyboard (WASD and/or arrows);
                                      controller support later

  Vehicle style                       Low-profile electric rental karts

  Visual direction                    Industrial indoor facility,
                                      concrete, barriers, overhead
                                      lighting

  Track design                        Multiple elevations with bridges,
                                      overpasses, underpasses, and ramps

  Initial handling                    Arcade-oriented but with believable
                                      momentum and grip

  Multiplayer                         Future possibility; not part of
                                      first prototype

  Project/repository name             `rental-kart-racing` (on GitHub:
                                      CiroNaut/rental-kart-racing)
  -----------------------------------------------------------------------

------------------------------------------------------------------------

## 7. How the user wants to learn

-   The user has prior hands-on experience using VS Code, npm,
    TypeScript, GitHub, and a TypeScript project (TrueTime).
-   The user is comfortable following terminal commands and working
    incrementally with AI assistance.
-   The user wants to learn Rust, not avoid it.
-   Explain Rust concepts as they arise: crates, modules, structs,
    enums, ownership/borrowing when relevant, Cargo, compilation
    targets, and WASM bindings.
-   Explain the relationship between Rust, WASM, TypeScript, Web
    Workers, and Three.js.
-   Do not overwhelm the user with a large theoretical course before
    making something visible.
-   Favor a visible, playable result early, then progressively deepen
    the implementation.

------------------------------------------------------------------------

## 8. Development log

### 2026-12-25 --- Project kickoff and architecture selected

-   User described interest in AI-assisted browser games, referencing
    LibreCorsa and Eaglercraft.
-   User chose a 3D go-kart racing game inspired by indoor rental-kart
    facilities such as K1 Speed.
-   User specifically wants multilevel indoor tracks with bridges and
    overpasses.
-   User chose to learn and use the Rust/WebAssembly architecture from
    the beginning, rather than starting in TypeScript and adding Rust
    later.
-   Proposed stack: Rust, WebAssembly, wasm-bindgen, Three.js,
    TypeScript, Vite; Web Worker likely when simulation integration
    warrants it. React remains optional/unresolved.
-   User confirmed installed environment:
    -   Node.js `v24.21.0`
    -   npm `11.19.0`
    -   Rust `1.101.0`
    -   Cargo `1.101.0`
    -   Git `2.56.1.windows.2`
-   No project source files have been created or verified yet.
-   Next action: ask user to run `rustup target list --installed` and
    inspect the result before proceeding.

### 2026-12-25 --- Handoff to Claude

-   Claude read the handoff document.
-   User confirmed: Rust installed and a `rental-kart-racing` folder
    created in VS Code.
-   No commands run and no source files created this session.
-   Next action: user runs `pwd` and `rustup target list --installed`.

------------------------------------------------------------------------

### 2026-12-25 --- WASM target installed

-   Ran `rustup target add wasm32-unknown-unknown` (succeeded).
-   Verified with `rustup target list --installed` and `(pwd).Path`.
-   User decided to leave React out for now.

------------------------------------------------------------------------

### 2026-12-25 --- First crate and GitHub

-   Ran `git init -b main` and `cargo new --lib crates/kart-physics`.
-   `cargo test`: 1 passed.
-   `git add` failed because of a nested `.git` in the crate; removed it,
    committed, and pushed to GitHub.
-   Use `--vcs none` with future `cargo new` commands.

------------------------------------------------------------------------

### 2026-12-25 --- Milestone 0 complete

-   Added `wasm-bindgen`; `add` now uses `u32` and is exported to
    JavaScript. `cargo test`: 1 passed.
-   Created `apps/web` (Vite vanilla TypeScript) and called `add` from
    the browser.
-   Added `wasm`, `dev`, and `build` npm scripts. Committed and pushed.

------------------------------------------------------------------------

### 2026-12-25 --- First 3D scene

-   Installed Three.js; added floor, lights, kart placeholder, oval test
    track, and warehouse walls. Committed and pushed.

------------------------------------------------------------------------

## 9. Next action checklist for the assistant

1.  Milestone 2, step 2: keyboard input module in `apps/web/src`.
2.  Step 3: connect Rust `Kart` to Three.js and add the follow camera.
3.  Update this handoff after meaningful progress and return the complete
    revised Markdown file.# Rental Kart Racing --- Project Handoff & Development Log

**Project status:** Milestones 1 and 2 complete; kart is drivable\
**Last updated:** 2026-12-25 (Claude session)\
**Primary purpose:** This file is the portable source of truth for
continuing the project across ChatGPT, Claude, or another coding
assistant.

------------------------------------------------------------------------

## 1. Instructions for any AI assistant continuing this project

You are helping the user develop a browser-based 3D indoor rental-kart
racing game. Read this entire document before recommending changes or
writing code.

### Continuity rules

1.  Treat this Markdown file as the project's current source of truth,
    but distinguish confirmed facts from plans, assumptions, and
    unverified ideas.
2.  Do not claim that code, files, commands, tests, builds, or
    deployments exist or succeeded unless the user or available tools
    have verified them.
3.  Do not silently change established project decisions. Explain
    material trade-offs and ask before changing the core architecture or
    project direction.
4.  Teach while building. Explain what each important command, file,
    dependency, and subsystem does. The user wants to learn Rust and the
    architecture, not merely receive a finished code dump.
5.  Give instructions appropriate for **Windows + VS Code +
    PowerShell**, unless the user says their environment changed.
6.  Prefer small, testable milestones. After each milestone, provide
    exact commands to run and ask for the relevant terminal output or
    observed behavior before assuming success.
7.  Keep code modular, maintainable, and suitable for gradual expansion.
    Avoid generating the entire game in one step.
8.  Be explicit about which commands run in the project root and which
    run inside a subfolder.
9.  Do not overwrite or delete user work without warning and obtaining
    permission.
10. If a dependency, API, framework feature, or tool version may have
    changed, verify it against current official documentation before
    relying on it.
11. Do not copy K1 Speed branding, logos, proprietary track designs, or
    unlicensed assets. Use it only as a broad reference for the indoor
    rental-kart experience.
12. At the end of **every substantive working session**, update this
    document and return the complete revised Markdown file to the user.

### Required handoff/update protocol

When you make progress:

-   Update **Current status**, **Decisions**, **Environment**,
    **Milestones**, and **Development log** as applicable.
-   Record exact commands run, files created/changed, dependency
    versions, test/build results, and unresolved errors.
-   Mark each item as one of:
    -   **Confirmed** --- directly verified by command output, inspected
        files, or user confirmation.
    -   **Planned** --- agreed direction not implemented yet.
    -   **Unverified** --- plausible but not checked.
    -   **Blocked** --- cannot proceed until a problem or missing detail
        is resolved.
-   Never erase useful historical entries. Add a dated development-log
    entry and update the current-state sections.
-   Return the entire updated `.md` file as an attachment or
    downloadable file, not just a summary or patch.
-   Tell the user to replace the prior copy in their shared handoff
    location with the new version. If you have permission and a
    supported Library/file tool, update the existing Library copy;
    otherwise provide the complete file for the user to import.
-   Preserve this cross-assistant protocol. ChatGPT and Claude should
    both follow it.

When starting from a handoff file returned by the other assistant,
reconcile it with the latest user-provided project files and terminal
output. If the handoff conflicts with actual code, tests, or newer user
instructions, call out the discrepancy and ask or resolve it
transparently.

------------------------------------------------------------------------

## 2. Game vision

### Working description

A browser-playable, 3D indoor electric rental-kart racing game inspired
by the general experience of commercial indoor karting facilities such
as K1 Speed.

The game should eventually feature indoor tracks with multiple
elevations, bridges, overpasses, underpasses, ramps, and tight technical
turns.

### Visual and gameplay direction

**Karts** - Low-profile electric rental-kart appearance. - Black chassis
with red bodywork as an initial visual direction. - Exposed wheels,
front/rear bumpers, steering wheel, and visible seat. - Distinctive but
fictional kart numbers and optional color variants.

**Drivers** - Visible driver seated in each kart. - Racing suits and
full-face helmets. - Distinct appearances or helmet/suit colors for
identifying opponents.

**Facility** - Large industrial warehouse interior. - Concrete floor,
guardrails, tire barriers, overhead industrial lighting. -
Spectator/viewing areas and supporting facility details as the project
matures.

**Track** - Multiple elevation levels. - Bridges and overpasses crossing
above other track sections. - Underpasses/tunnels, ramps, hairpins,
chicanes, and elevation transitions. - Track geometry and collision
geometry must account for true 3D position, not just a flat 2D map.

**Initial game style** - Arcade-oriented rental-kart handling rather
than a professional motorsport simulator. - Driving should feel
responsive and fun while retaining believable momentum, traction,
braking, and collisions.

### Inspiration and references

-   K1 Speed: https://www.k1speed.com/
-   LibreCorsa: https://librecorsa.org/
-   Eaglercraft: https://eaglercraft.com/play?version=26.3

These are references for inspiration and browser-delivered gaming. Do
not assume their internal technology is identical. Verify implementation
details from primary source repositories/documentation before using them
as architectural facts.

------------------------------------------------------------------------

## 3. Agreed technical direction

**Confirmed user preference:** Use the Rust/WebAssembly-oriented
architecture from the beginning. The user specifically wants to learn
Rust and this development architecture.

### Proposed stack

  ----------------------------------------------------------------------------
  Technology                   Intended responsibility Status
  ---------------------------- ----------------------- -----------------------
  Rust                         Vehicle simulation and  Planned
                               performance-sensitive
                               game logic

  WebAssembly                  Compile Rust code for   Planned
  (`wasm32-unknown-unknown`)   browser execution

  `wasm-bindgen`               Interoperate between    Planned
                               Rust/WASM and
                               JavaScript/TypeScript

  Three.js                     3D scene, track, kart   Planned
                               visuals, cameras,
                               lighting, rendering

  TypeScript                   Browser-side game       Planned
                               orchestration, input,
                               state, and integration

  Vite                         Local development       Planned
                               server and frontend
                               build tooling

  Web Worker                   Run physics separately  Planned
                               from the rendering/UI
                               thread when appropriate

  React                        Optional UI layer for   Deferred
                               menus/settings/HUD;
                               add only if the UI
                               needs it

  Blender                      Create or edit kart,    Planned / optional
                               driver, facility, and
                               track assets

  Git + GitHub                 Version control and     Planned
                               remote backup

  Cloudflare Pages or similar  Host the browser build  Later
  ----------------------------------------------------------------------------

**Decision (user confirmed, 2026-12-25):** Leave React out for now.
Focus learning on Rust, WebAssembly, and Three.js.

### Architectural principles

-   Three.js is a rendering library, not a complete game engine. Game
    systems such as track logic, race management, AI, and vehicle
    simulation must be implemented or integrated.
-   Rust should own the authoritative vehicle simulation once the
    Rust/WASM subsystem is introduced.
-   TypeScript should collect player input and communicate it to the
    physics subsystem, then use returned state to update Three.js
    objects.
-   Rendering and physics should be decoupled. Do not assume they must
    run at the same frequency.
-   A Web Worker is a likely approach for isolating the simulation from
    the browser UI/rendering thread, but introduce it when the first
    physics integration justifies the added complexity.
-   Keep the first implementation single-player and local. Online
    multiplayer, accounts, leaderboards, and cloud saves are future
    features, not initial requirements.
-   Use a fixed or controlled physics timestep and interpolate visual
    transforms as needed to avoid tying physics behavior to frame rate.
-   Track geometry must be represented in 3D, including elevation. A
    future track definition should support a centerline/path, width,
    elevation, banking, barriers, and collision geometry. The exact data
    model should be designed and tested rather than prematurely fixed.

### Suggested initial repository shape (not yet created)

This is a proposed starting point, not a record of existing files:

``` text
rental-kart-racing/
├─ apps/
│  └─ web/                  # Vite + TypeScript + Three.js frontend
├─ crates/
│  └─ kart-physics/         # Rust vehicle simulation compiled to WASM
├─ assets/
│  ├─ models/
│  ├─ textures/
│  └─ audio/
├─ docs/
├─ Cargo.toml               # Rust workspace manifest, if workspace is used
├─ package.json             # npm workspace/root scripts, if appropriate
├─ README.md
└─ .gitignore
```

The assistant should choose a simple, well-supported workspace
arrangement and explain it before creating the structure. Avoid
unnecessary monorepo complexity until it provides a concrete benefit.

------------------------------------------------------------------------

## 4. Development milestones

Milestones are sequential. Do not mark a milestone complete without
verification.

### Milestone 0 --- Environment and project setup

**Status: Complete (2026-12-25).**

-   [x] Confirm Node.js, npm, Rust, Cargo, and Git are installed.
-   [x] Check installed Rust compilation targets.
-   [x] Install `wasm32-unknown-unknown` if missing.
-   [x] Confirm `wasm-bindgen` tooling approach and compatible versions.
-   [x] Create project directory.
-   [x] Initialize Git and push to GitHub.
-   [x] Create minimal frontend and Rust crate.
-   [x] Add a repeatable development/build workflow.
-   [x] Confirm a minimal Rust function can be called from the browser
    through WASM.

### Milestone 1 --- First 3D indoor environment

**Status: Complete (2026-12-25).**

-   [x] Render a Three.js scene in the browser.
-   [x] Add floor, walls, lighting, camera, and a simple test track.
-   [x] Add a temporary kart placeholder.
-   [x] Establish a third-person chase camera.
-   [x] Verify stable browser rendering.

### Milestone 2 --- First drivable kart

-   [x] Add keyboard input (WASD and/or arrow keys).
-   [x] Implement acceleration, braking, steering, and reverse.
-   [x] Add basic momentum and speed limits.
-   [x] Connect Rust/WASM simulation output to the Three.js kart.
-   [x] Add a speed display.
-   [x] Test driving around a simple circuit.

### Milestone 3 --- Vehicle handling and track interaction

-   [ ] Improve traction, friction, grip, and turning response.
-   [ ] Add drift/sliding behavior appropriate for rental karts.
-   [ ] Add walls/barriers and collision response.
-   [ ] Separate physics updates from rendering as appropriate.
-   [ ] Test different surfaces only if useful to gameplay.

### Milestone 4 --- Multilevel track system

-   [ ] Define a 3D track path/centerline representation.
-   [ ] Generate road mesh and barriers from track data.
-   [ ] Support elevation changes and ramps.
-   [ ] Support bridges, overpasses, and underpasses.
-   [ ] Ensure collision geometry follows elevation.
-   [ ] Add checkpoints and a valid lap route.
-   [ ] Build a first indoor warehouse circuit.

### Milestone 5 --- Race systems

-   [ ] Start lights/countdown.
-   [ ] Lap and checkpoint tracking.
-   [ ] Race timer and position display.
-   [ ] Finish conditions and results screen.
-   [ ] Basic audio feedback.

### Milestone 6 --- Opponents and game content

-   [ ] AI drivers following a track path.
-   [ ] Opponent collision/avoidance behavior.
-   [ ] Kart and driver visual variations.
-   [ ] Additional tracks and layouts.
-   [ ] Menus, settings, and progression.
-   [ ] Optional controller support.

### Milestone 7 --- Publishing and online features

-   [ ] Production browser build and hosting.
-   [ ] Performance and compatibility testing.
-   [ ] Save settings/progress if needed.
-   [ ] Evaluate multiplayer architecture only after the local game is
    solid.
-   [ ] Consider accounts, leaderboards, and online race sessions.

------------------------------------------------------------------------

## 5. Confirmed development environment

User supplied the following PowerShell terminal output on 2026-12-25:

  Tool            Confirmed version/output
  --------------- ----------------------------------------
  Node.js         `v24.21.0`
  npm             `11.19.0`
  Rust compiler   `rustc 1.101.0 (4fe83d837 2026-12-22)`
  Cargo           `cargo 1.101.0 (6ba5b4792 2026-12-16)`
  Git             `git version 2.56.1.windows.2`

**Confirmed:** Rust is installed. The user has created a
`rental-kart-racing` folder in VS Code (user confirmation; full path and
contents not yet inspected).

**Confirmed (terminal output, 2026-12-25):** Folder path is
`C:\Users\jsian\Documents\Scripts\Website Scripts\rental-kart-racing`
(contains spaces; quote it in commands). Installed Rust targets:
`x86_64-pc-windows-msvc`, `wasm32-unknown-unknown`.

**Confirmed (2026-12-25):** `wasm-pack` (installed with
`cargo install wasm-pack --locked`), `wasm-bindgen` 0.2.131, Vite
`^8.4.5`, TypeScript `~7.1.2`. The browser showed `Rust says 2 + 3 = 5`
(user confirmation). Code inspected on GitHub at commit `073f413`.

**Build workflow:** in `apps/web`, `npm run dev` runs wasm-pack (output
in `apps/web/src/wasm`, not committed) and then Vite. Restart it after
changing Rust code. `npm run build` is defined but **unverified**.

**Confirmed (2026-12-25, commit `2eef552`):** `three` and
`@types/three` installed. `apps/web/src/main.ts` holds the renderer,
camera, lights, floor, and box kart; `src/track.ts` holds the oval road
and walls. Screenshot confirmed rendering. Unused Vite template files
removed. TypeScript check and Vite build passed in Claude's environment
(large-chunk warning only; wasm-pack step not rerun there).

`main.ts` does not currently call Rust.

**Milestone 2, step 1 done:** `crates/kart-physics/src/kart.rs` holds the
`Kart` struct and `update(throttle, steer, dt)` with 5 tests, which pass.
`lib.rs` only re-exports `Kart`; the sample `add` function is removed.
Coordinates: heading 0 faces -z, positive turns left. `Kart` is not yet
exported with `wasm_bindgen`. Tuning values are untested starting guesses.

**Milestone 2 done (user confirmed driving):** `Kart` is exported with
`wasm_bindgen`; `apps/web/src/input.ts` reads WASD/arrows; `main.ts` runs a
fixed 1/60 s physics step (no visual interpolation yet) and a follow camera.
No collisions: the kart passes through walls. User feedback: drives nicely
for a first test, but handling needs tuning to feel like a real go-kart.

### Next step

Milestone 3: tune handling (constants in `kart.rs`), then add wall
collision in Rust.

------------------------------------------------------------------------

## 6. Current project decisions

  -----------------------------------------------------------------------
  Topic                               Current decision
  ----------------------------------- -----------------------------------
  Game                                3D indoor rental-kart racing

  Inspiration                         K1 Speed-style indoor rental
                                      karting; LibreCorsa as a
                                      browser-game reference

  Primary learning goal               Learn Rust and the browser/WASM
                                      game architecture while building a
                                      real game

  Architecture                        Rust + WebAssembly + Three.js +
                                      TypeScript

  Initial platform                    Browser

  Initial mode                        Single-player/local prototype

  Initial camera                      Third-person chase camera

  Initial controls                    Keyboard (WASD and/or arrows);
                                      controller support later

  Vehicle style                       Low-profile electric rental karts

  Visual direction                    Industrial indoor facility,
                                      concrete, barriers, overhead
                                      lighting

  Track design                        Multiple elevations with bridges,
                                      overpasses, underpasses, and ramps

  Initial handling                    Arcade-oriented but with believable
                                      momentum and grip

  Multiplayer                         Future possibility; not part of
                                      first prototype

  Project/repository name             `rental-kart-racing` (on GitHub:
                                      CiroNaut/rental-kart-racing)
  -----------------------------------------------------------------------

------------------------------------------------------------------------

## 7. How the user wants to learn

-   The user has prior hands-on experience using VS Code, npm,
    TypeScript, GitHub, and a TypeScript project (TrueTime).
-   The user is comfortable following terminal commands and working
    incrementally with AI assistance.
-   The user wants to learn Rust, not avoid it.
-   Explain Rust concepts as they arise: crates, modules, structs,
    enums, ownership/borrowing when relevant, Cargo, compilation
    targets, and WASM bindings.
-   Explain the relationship between Rust, WASM, TypeScript, Web
    Workers, and Three.js.
-   Do not overwhelm the user with a large theoretical course before
    making something visible.
-   Favor a visible, playable result early, then progressively deepen
    the implementation.

------------------------------------------------------------------------

## 8. Development log

### 2026-12-25 --- Project kickoff and architecture selected

-   User described interest in AI-assisted browser games, referencing
    LibreCorsa and Eaglercraft.
-   User chose a 3D go-kart racing game inspired by indoor rental-kart
    facilities such as K1 Speed.
-   User specifically wants multilevel indoor tracks with bridges and
    overpasses.
-   User chose to learn and use the Rust/WebAssembly architecture from
    the beginning, rather than starting in TypeScript and adding Rust
    later.
-   Proposed stack: Rust, WebAssembly, wasm-bindgen, Three.js,
    TypeScript, Vite; Web Worker likely when simulation integration
    warrants it. React remains optional/unresolved.
-   User confirmed installed environment:
    -   Node.js `v24.21.0`
    -   npm `11.19.0`
    -   Rust `1.101.0`
    -   Cargo `1.101.0`
    -   Git `2.56.1.windows.2`
-   No project source files have been created or verified yet.
-   Next action: ask user to run `rustup target list --installed` and
    inspect the result before proceeding.

### 2026-12-25 --- Handoff to Claude

-   Claude read the handoff document.
-   User confirmed: Rust installed and a `rental-kart-racing` folder
    created in VS Code.
-   No commands run and no source files created this session.
-   Next action: user runs `pwd` and `rustup target list --installed`.

------------------------------------------------------------------------

### 2026-12-25 --- WASM target installed

-   Ran `rustup target add wasm32-unknown-unknown` (succeeded).
-   Verified with `rustup target list --installed` and `(pwd).Path`.
-   User decided to leave React out for now.

------------------------------------------------------------------------

### 2026-12-25 --- First crate and GitHub

-   Ran `git init -b main` and `cargo new --lib crates/kart-physics`.
-   `cargo test`: 1 passed.
-   `git add` failed because of a nested `.git` in the crate; removed it,
    committed, and pushed to GitHub.
-   Use `--vcs none` with future `cargo new` commands.

------------------------------------------------------------------------

### 2026-12-25 --- Milestone 0 complete

-   Added `wasm-bindgen`; `add` now uses `u32` and is exported to
    JavaScript. `cargo test`: 1 passed.
-   Created `apps/web` (Vite vanilla TypeScript) and called `add` from
    the browser.
-   Added `wasm`, `dev`, and `build` npm scripts. Committed and pushed.

------------------------------------------------------------------------

### 2026-12-25 --- First 3D scene

-   Installed Three.js; added floor, lights, kart placeholder, oval test
    track, and warehouse walls. Committed and pushed.

------------------------------------------------------------------------

### 2026-12-25 --- First drive

-   Added kart movement model in Rust (5 tests), keyboard input, and the
    Rust-to-Three.js connection with chase camera. Committed and pushed.

------------------------------------------------------------------------

## 9. Next action checklist for the assistant

1.  Milestone 3: ask the user what feels unlike a real kart, then tune.
2.  Add walls/barrier collision, with tests.
3.  Update this handoff after meaningful progress and return the complete
    revised Markdown file.

**End of handoff document.**

**End of handoff document.**