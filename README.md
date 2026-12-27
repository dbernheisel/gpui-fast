# GPUI Fast

## This fork's patches

`dbernheisel/gpui-fast` is upstream [longbridge/gpui-fast](https://github.com/longbridge/gpui-fast) plus the patches below, kept for Shade and the apps built on it. Each `shade/<topic>-<upstream commit>` branch is one line of them on that upstream commit; consumers pin a commit of the newest. Old branches stay, so old pins stay fetchable: never force-push or delete one.

The current line is `shade/patches-749e905`: upstream `main` at `749e905` (0.1.24 and 15 commits; it follows zed-industries/gpui at `b0c463b`, which renamed the platform and renderer crates, and draws with wgpu 31.0.1 from crates.io) and these commits, oldest first. `git log upstream/main..shade/patches-749e905` lists the same.

| Commit | Patch | Why we carry it | Ticket |
| --- | --- | --- | --- |
| `484e0f3` | Paint a subtree scaled about a point (`Window::fast_with_paint_scale`, `PaintScale`): layout, hit testing, the pointer and mouse events stay local to the scope, and glyphs, emoji and SVGs rasterize at a quarter octave and draw at the exact size. | Shade's `<Canvas>` zooms its regions and nodes without laying them out again. | SHD-6063, SHD-6067 |
| `209fe59` | Continuous (squircle) corners: `CornerStyle::{Circular, Continuous}` on quads, shadows, sprites, borders and clips, in the Metal, WGSL and HLSL shaders. | Apps on Shade draw SwiftUI's continuous corners on GPUI. | PHA-6541 |
| `7a990b1` | A manual (ignored) GPU timing of continuous corners against circular ones on Metal. | The evidence that continuous corners cost no more to draw. | PHA-6541 |
| `c5aa670` | A blurred continuous corner fades to a circle as the blur grows. | Heavy shadows on continuous corners match an exact Gaussian blur. | PHA-6541 |
| `6f6f4f1` | `Window::fast_native_key_code` (the XKB keycode) on Wayland and X11, and a Linux test that GPUI's wgpu device can import DMABUFs. Until wgpu 31 the patch had to request a device feature for the import; wgpu 31 enables the extensions whenever the driver offers them. | A terminal app on Linux paints libghostty's DMABUF frames on GPUI's device and hands libghostty the native key code. | PHA-6603 |
| `da273c7` | Keystrokes a pending multi-key binding replays read no native key code. | The replayed keys would otherwise read the code of the key that ended the binding. | PHA-6603 |
| `1b07394` | macOS: setting the menu bar replaces its actions, keeping only the last bar's, instead of every action a menu ever held. | Shade's app menus set the bar after every change, which grew upstream's table for as long as the app ran. | SHD-6076 |
| `Keep the gpui feature windows-manifest-provided-by-host` | An empty `windows-manifest-provided-by-host` feature on `gpui`. Upstream moved the Windows manifest, and the feature, to `gpui_platform`. | Shade's GPUI Kit fork (0.13) asks `gpui-fast` for the feature. Without it Cargo takes crates.io's 0.1.22 for GPUI Kit, and two GPUIs compile. Drop it once GPUI Kit is 1.1 or later. An app that embeds its own manifest asks `gpui_platform` for the feature. | PHA-6808 |
| (after these) | This section, and `release/`: the crates as crates.io names them (`gpui-fast-*`, stamped 0.1.24, the newest published version, though no published version has this base's sources), from `script/prepare-release.ts`. Since #250 they take `gpui_util`, `gpui_sum_tree`, `gpui_refineable`, `gpui_http_client`, `gpui_shared_string` and `gpui_bench_metrics` from crates.io at `=0.3.0` (none of our patches touch them). | Cargo finds a git dependency's crate by name, and upstream's crates are named `gpui`, `gpui_platform`…; `release/` lets a consumer pin `gpui-fast` by commit and `[patch.crates-io]` the crates that ask crates.io for it (GPUI Kit). | |

Upstream has since taken one patch an earlier line carried: `8837dcd` (hide native surfaces on Windows without `IDCompositionVisual3`) is upstream's #206.

`script/check-upstream` reports 12 violations on this line, all from the continuous corners patch's struct fields, shaders and benches; the lines before reported the same 12.

### Rebasing the patches

1. Fetch upstream and start a branch at its `main` (or the commit to rebase onto), with no upstream tracking: `git fetch upstream && git switch -c shade/patches-<short sha> upstream/main && git branch --unset-upstream`. Never push to `upstream`.
2. Export the patches without `release/` and this README's section, and apply them: `git format-patch -o /tmp/patches <old upstream base>..<old line> -- . ':(exclude)release' ':(exclude)README.md'`, then `git am -3 /tmp/patches/*.patch`.
3. Drop a patch upstream already has: `git cherry -v upstream/main <old line>` marks it `-`, or compare `git diff C^ C -- crates | git patch-id` with upstream's commit.
4. On a conflict, look at every file `git status` lists, not just the last few lines git prints, and run `git grep -nE '^(<<<<<<<|>>>>>>>) '` before `git am --continue`. Most conflicts are two fields or hooks added at the same place; keep both. In `script/upstream-allowlist`, keep upstream's line and raise its numbers by what the patch added to them, and add the reason the patch added. `added=` and `removed=` add up that way, but `hunk=` is the largest single hunk, so set it to what `script/check-upstream` measures.
5. Build and fix what the merge broke without a conflict (new upstream struct fields, changed signatures, a file `git am` added in a crate folder upstream has renamed, a paint path upstream rewrote beside a patch's hook), each fix squashed into the patch it belongs to (`git commit --fixup=<patch>`, then `GIT_SEQUENCE_EDITOR=true git rebase -i --autosquash upstream/main`).
6. Run CI's checks (`.github/workflows/ci.yml`): `cargo fmt -p gpui -p gpui_perf -- --check`, `cargo clippy -p gpui -p gpui_perf --all-targets --features gpui/test-support -- -D warnings`, `cargo test -p gpui --features test-support`, and the platform tests for your OS, plus `script/check-upstream`. On Linux also run `cargo test -p gpui_renderer_wgpu --features test-support -- --test-threads=1`: in parallel, upstream's own tests crash in the Vulkan driver (seen on RADV). On macOS, if `gpui_apple`'s build script says the Metal Toolchain is missing, compare `xcrun -sdk macosx metal --version` with `xcrun -sdk "$(xcrun --show-sdk-path)" metal --version` and set `SDKROOT` to the form that works (`SDKROOT=macosx` when the toolchain is a downloaded component).
7. Update the table above with the new commits.
8. Regenerate `release/` with the newest published version whose sources match the base (compare `~/.cargo/registry/src/*/gpui-fast-<version>/src` with the script's output; when none does, the newest published version, which is what GPUI Kit's `^` requirement accepts): `bun script/prepare-release.ts --tag v<version>` (bun 1.4 or later), replace `release/` with `target/release-workspace`, and make its `LICENSE-APACHE` links relative. The crates' `README.md` are links to the root one since upstream's #260, and the script writes through them: add `rmSync(resolve(target, "README.md"), { force: true });` after its `cpSync(source, target, …)` for the run, and check that `git status` shows no change outside `release/`. The links are fixed with `cd release && for l in $(find . -type l); do ln -sfh ../../LICENSE-APACHE $l; done`. Commit it last.
9. Push the new branch to `origin` (a new branch: never force-push), then move every consumer's pin, each with its `Cargo.lock`: Shade's `rust/Cargo.toml`, `rust/shade_gpui/Cargo.toml` and `quickstart/hello`, and each app that copies them.

# gpui-fast-platform

GPUI with gpui-fast rendering and layout optimizations.

Source and documentation: [https://github.com/longbridge/gpui-fast](https://github.com/longbridge/gpui-fast).

Forked from Zed's GPUI; distributed under Apache-2.0.

Use the core as `gpui = { package = "gpui-fast", version = "0.999.0" }` to preserve paths emitted by its macros.
