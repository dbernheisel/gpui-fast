# GPUI Fast

## This fork's patches

`dbernheisel/gpui-fast` is upstream [longbridge/gpui-fast](https://github.com/longbridge/gpui-fast) plus the patches below, kept for Shade and the apps built on it. Each `shade/<topic>-<upstream commit>` branch is one line of them on that upstream commit; consumers pin a commit of the newest. Old branches stay, so old pins stay fetchable: never force-push or delete one.

The current line is `shade/patches-ac55a1d`: upstream `main` at `ac55a1d` (0.1.22 and seven commits, the newest of them #250, which takes the crates gpui-fast doesn't change from the official GPUI 0.3.0 on crates.io and follows zed-industries/gpui) and these commits, oldest first. `git log upstream/main..shade/patches-ac55a1d` lists the same.

| Commit | Patch | Why we carry it | Ticket |
| --- | --- | --- | --- |
| `8a3b5b5` | Paint a subtree scaled about a point (`Window::fast_with_paint_scale`, `PaintScale`): layout, hit testing, the pointer and mouse events stay local to the scope, and glyphs, emoji and SVGs rasterize at a quarter octave and draw at the exact size. | Shade's `<Canvas>` zooms its regions and nodes without laying them out again. | SHD-6063, SHD-6067 |
| `ce903e9` | Continuous (squircle) corners: `CornerStyle::{Circular, Continuous}` on quads, shadows, sprites, borders and clips, in the Metal, WGSL and HLSL shaders. | Apps on Shade draw SwiftUI's continuous corners on GPUI. | PHA-6541 |
| `88c3a4e` | A manual (ignored) GPU timing of continuous corners against circular ones on Metal. | The evidence that continuous corners cost no more to draw. | PHA-6541 |
| `4101477` | A blurred continuous corner fades to a circle as the blur grows. | Heavy shadows on continuous corners match an exact Gaussian blur. | PHA-6541 |
| `79bd16b` | DMABUF import on GPUI's wgpu device, and `Window::fast_native_key_code` (the XKB keycode) on Wayland and X11. | A terminal app on Linux paints libghostty's DMABUF frames on GPUI's device and hands libghostty the native key code. | PHA-6603 |
| `efd46d9` | Keystrokes a pending multi-key binding replays read no native key code. | The replayed keys would otherwise read the code of the key that ended the binding. | PHA-6603 |
| `1602a3b` | macOS: setting the menu bar replaces its actions, keeping only the last bar's, instead of every action a menu ever held. | Shade's app menus set the bar after every change, which grew upstream's table for as long as the app ran. | SHD-6076 |
| (after these) | This section, and `release/`: the crates as crates.io names them (`gpui-fast-*`, stamped 0.1.22, the newest published version, though no published version has this base's sources), from `script/prepare-release.ts`. Since #250 they take `gpui_util`, `gpui_sum_tree`, `gpui_refineable`, `gpui_http_client`, `gpui_shared_string` and `gpui_bench_metrics` from crates.io at `=0.3.0` (none of our patches touch them), and `gpui-fast-ios` is new. | Cargo finds a git dependency's crate by name, and upstream's crates are named `gpui`, `gpui_platform`…; `release/` lets a consumer pin `gpui-fast` by commit and `[patch.crates-io]` the crates that ask crates.io for it (GPUI Kit). | |

Upstream has since taken one patch an earlier line carried: `8837dcd` (hide native surfaces on Windows without `IDCompositionVisual3`) is upstream's #206.

`script/check-upstream` reports 12 violations on this line, all from the continuous corners patch's struct fields and benches; the lines before reported the same 12.

### Rebasing the patches

1. Fetch upstream and start a branch at its `main` (or the commit to rebase onto), with no upstream tracking: `git fetch upstream && git switch -c shade/patches-<short sha> upstream/main && git branch --unset-upstream`. Never push to `upstream`.
2. Export the patches without `release/` and this README's section, which come last, and apply them: `git format-patch -o /tmp/patches <old upstream base>..<old line>~2 -- . ':(exclude)release'`, then `git am -3 /tmp/patches/*.patch`.
3. Drop a patch upstream already has: `git cherry -v upstream/main <old line>` marks it `-`, or compare `git diff C^ C -- crates | git patch-id` with upstream's commit.
4. On a conflict, look at every file `git status` lists, not just the last few lines git prints, and run `git grep -nE '^(<<<<<<<|>>>>>>>) '` before `git am --continue`. Most conflicts are two fields or hooks added at the same place; keep both. In `script/upstream-allowlist`, keep upstream's line and raise its numbers by what the patch added to them, and add the reason the patch added. `added=` and `removed=` add up that way, but `hunk=` is the largest single hunk, so set it to what `script/check-upstream` measures.
5. Build and fix what the merge broke without a conflict (new upstream struct fields, changed signatures), each fix squashed into the patch it belongs to (`git commit --fixup=<patch>`, then `GIT_SEQUENCE_EDITOR=true git rebase -i --autosquash upstream/main`).
6. Run CI's checks (`.github/workflows/ci.yml`): `cargo fmt -p gpui -p gpui_perf -- --check`, `cargo clippy -p gpui -p gpui_perf --all-targets --features gpui/test-support -- -D warnings`, `cargo test -p gpui --features test-support`, and the platform tests for your OS, plus `script/check-upstream`. On macOS, if `gpui_apple`'s build script says the Metal Toolchain is missing, compare `xcrun -sdk macosx metal --version` with `xcrun -sdk "$(xcrun --show-sdk-path)" metal --version` and set `SDKROOT` to the form that works (`SDKROOT=macosx` when the toolchain is a downloaded component).
7. Update the table above with the new commits.
8. Regenerate `release/` with the newest published version whose sources match the base (compare `~/.cargo/registry/src/*/gpui-fast-<version>/src` with the script's output; when none does, the newest published version, which is what GPUI Kit's `^` requirement accepts): `bun script/prepare-release.ts --tag v<version>` (bun 1.4 or later), replace `release/` with `target/release-workspace`, and make its `LICENSE-APACHE` links relative (`cd release && for l in $(find . -type l); do d=$(dirname $l | tr -cd / | wc -c); up="../"; for i in $(seq 1 $d); do up="../$up"; done; ln -sfh "${up}LICENSE-APACHE" $l; done`). Commit it last.
9. Push the new branch to `origin` (a new branch: never force-push), then move every consumer's pin, each with its `Cargo.lock`: Shade's `rust/Cargo.toml` and `rust/shade_gpui/Cargo.toml`, and each app that copies them.

A performance-focused fork of [Zed's GPUI](https://gpui.rs) with incremental rendering and native window composition. [v0.1.0](https://github.com/longbridge/gpui-fast/releases/tag/v0.1.0) is available on crates.io. The project remains experimental.

- **Retained Mode** reuses unchanged views, layout nodes and text measurements.
- **Scroll layers** reuse cached GPU tiles and list rows while scrolling, on macOS, Linux and Windows.
- **Window composition** embeds native content while keeping GPUI menus, popovers and dialogs above it.

## Performance vs GPUI

The `gpui_perf` showcase is a component gallery written the way GPUI Kit's is: a sidebar of 243 pages, a 5,000-row data table, a list of 5,000 messages, and a trading workspace that a stream of quotes updates. Built once on GPUI Fast and once on upstream GPUI (the `gpui-pre` 0.3.7 snapshot), scrolling at 32 px a frame, at up to 144 frames per second on Linux, release builds. Main-thread CPU per frame (median) and the CPU of the whole process (100% = one core):

| Scenario | GPUI | GPUI Fast |
| --- | --- | --- |
| A spinner animating | 5.91 ms, 85% CPU | 0.73 ms, 11% CPU (−88%) |
| Scrolling the sidebar | 5.95 ms, 86% CPU | 0.79 ms, 12% CPU (−87%) |
| Scrolling a page of components | 5.96 ms, 82% CPU | 0.79 ms, 12% CPU (−87%) |
| Scrolling the data table | 3.07 ms, 44% CPU | 0.54 ms, 8% CPU (−82%) |
| Refreshing the table every 33 ms | 11% CPU | 2% CPU |
| Scrolling the list | 2.66 ms, 39% CPU | 0.39 ms, 6% CPU (−85%) |
| Streaming quotes into the workspace | 5.06 ms, 43% CPU | 1.35 ms, 15% CPU (−73%) |
| Scrolling the workspace's watchlist | 5.23 ms, 77% CPU | 1.33 ms, 24% CPU (−75%) |
| Hovering the workspace's watchlist | 5.16 ms, 42% CPU | 1.32 ms, 14% CPU (−74%) |

Each figure is the mean of two runs alternating between the two builds. While the watchlist scrolls, GPUI draws 124 frames a second and GPUI Fast 144, so that row's process CPU does not compare directly. Results depend on the workload. To reproduce:

```sh
cargo run -p gpui_perf --release -- --auto
cargo run -p gpui_perf --release --no-default-features --features upstream -- --auto
```

In GPUI Kit's own story gallery (`gpui-pre` 0.3.9 against GPUI Fast 0.1.7, 60 Hz), scrolling used less CPU on 75 of 76 stories, 37% less on average; see [Story scroll CPU against gpui-pre](docs/story-scroll-cpu.md).

## Retained Mode

GPUI Fast tracks rendering dependencies and rebuilds only what changed: a window of 60 panel views that stays still costs 0.19 ms a frame instead of 3.31 ms with retention turned off. See [Retained Mode](docs/retained-mode.md) and [Scroll layers](docs/scroll-layers.md) for measurements and implementation details.

## Window composition

Opt-in composition supports macOS, Windows and Linux (Wayland and X11), based on [zed#62379](https://github.com/zed-industries/zed/pull/62379). GPUI menus, popovers and dialogs, including their shadows and translucent backdrops, render above the native content on all three:

| Platform | Native content | GPUI overlays |
| --- | --- | --- |
| macOS | AppKit view (WKWebView) | Overlay layer |
| Windows | WebView2 composition | Overlay layer |
| Linux (Wayland) | Subsurface | Overlay subsurfaces |
| Linux (X11) | Child window (WebKitGTK) | Overlay window blended by the compositing manager; cut out of the native content without one |

```sh
# WKWebView on macOS, WebView2 on Windows, a GPU surface of its own on Linux
cargo run -p gpui_perf --example native_webview
# A WebKitGTK page on Linux X11 or XWayland
cargo run -p gpui_perf --example linux_webview
```

## Using it

Alias the published crates to GPUI's library names:

```toml
[dependencies]
gpui = { package = "gpui-fast", version = "0.1.0" }
gpui_platform = { package = "gpui-fast-platform", version = "0.1.0", features = ["wayland", "x11"] }
```

The platform features above select Linux backends; omit them on macOS and Windows. GPUI Kit applications should follow the [compatibility setup](compat/README.md) to use the same GPUI core.

Changes to render state outside tracked entities, globals and list/scroll state need `cx.notify()`. See [Retained Mode](docs/retained-mode.md#what-an-application-needs-to-know) for details.

## Following upstream

v0.1.0 includes Zed's GPUI through [`a1b71072e5`](https://github.com/zed-industries/zed/commit/a1b71072e5b43faef437b471e988fbb5f972c99c). Upstream is now GPUI's own repository, [zed-industries/gpui](https://github.com/zed-industries/gpui); [UPSTREAM](UPSTREAM) records the revision for the current checkout.

GPUI Fast keeps its implementation in `fast/` modules with small hooks into upstream code, making future syncs easier. See [Architecture](docs/architecture.md) and [Contributing](CONTRIBUTING.md) for design, building and testing.

## License

Apache-2.0 — copyright Zed Industries, Inc. This is a modified fork; see [LICENSE-APACHE](LICENSE-APACHE).
