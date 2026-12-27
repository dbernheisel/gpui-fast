// Modified by Longbridge for gpui-fast.
//! Identical real-div pixel regressions run by each GPU renderer.

use super::{assert_same_pixels, pixel, render_div_fixture};
use gpui::px;

/// The command-palette regression from zed#37480: a rounded palette has a
/// header above the input and list. Its radius belongs only to the palette's
/// outer corners, never to the input's or list row's own clipping rectangle.
#[gpui::test]
fn rounded_overflow_command_palette_rows_keep_square_corners(cx: &mut gpui::TestAppContext) {
    use gpui::{ParentElement as _, Styled as _};
    let (pixels, side) = render_div_fixture(cx, || {
        let row = |height, color| {
            gpui::div()
                .w_full()
                .h(px(height))
                .flex_shrink_0()
                .overflow_hidden()
                .bg(color)
        };
        gpui::div().size(px(64.)).bg(gpui::white()).child(
            gpui::div()
                .flex()
                .flex_col()
                .size(px(64.))
                .rounded(px(16.))
                .overflow_hidden()
                .child(row(16., gpui::black()))
                .child(row(16., gpui::red()))
                .child(row(8., gpui::blue()))
                .child(row(8., gpui::black()))
                // Not `gpui::green()`, whose green channel is 127.5 of 255:
                // renderers round it either way.
                .child(row(16., gpui::rgb(0x00ff00).into())),
        )
    });
    let sample = |x, y| pixel(&pixels, side, x * side / 64, y * side / 64);
    // Check all four input and selected-row corners, not just their centres.
    for x in [0, 63] {
        for y in [16, 31] {
            assert_eq!(
                sample(x, y),
                [255, 0, 0, 255],
                "input corner acquired the palette radius at ({x}, {y})"
            );
        }
        for y in [32, 39] {
            assert_eq!(
                sample(x, y),
                [0, 0, 255, 255],
                "selected row acquired the palette radius at ({x}, {y})"
            );
        }
        assert_eq!(sample(x, 0), [255, 255, 255, 255]);
        assert_eq!(sample(x, 63), [255, 255, 255, 255]);
    }
    assert_eq!(sample(32, 0), [0, 0, 0, 255]);
    assert_eq!(sample(32, 63), [0, 255, 0, 255]);
}

#[gpui::test]
fn rounded_overflow_deep_stack_preserves_clips(cx: &mut gpui::TestAppContext) {
    use gpui::{ParentElement as _, Styled as _};
    let (pixels, side) = render_div_fixture(cx, || {
        let mut child = gpui::div().size(px(64.)).bg(gpui::black());
        // Distinct geometry prevents identical-scope deduplication. This also
        // exceeds Metal's 4096-byte inline fragment parameter limit.
        for depth in 0..100 {
            child = gpui::div()
                .size(px(64.))
                .rounded(px(20. + depth as f32 * 0.01))
                .overflow_hidden()
                .child(child);
        }
        gpui::div().size(px(64.)).bg(gpui::white()).child(child)
    });
    assert_eq!(pixel(&pixels, side, 0, 0), [255, 255, 255, 255]);
    assert_eq!(pixel(&pixels, side, side / 2, side / 2), [0, 0, 0, 255]);
}

#[gpui::test]
fn rounded_overflow_transparent_unequal_borders_clip_padding_edge(cx: &mut gpui::TestAppContext) {
    use gpui::{ParentElement as _, Styled as _};
    let (pixels, side) = render_div_fixture(cx, || {
        let mut parent = gpui::div().size(px(64.)).rounded(px(24.)).overflow_hidden();
        parent.style().border_widths.left = Some(px(8.).into());
        parent.style().border_widths.top = Some(px(4.).into());
        parent.style().border_widths.right = Some(px(2.).into());
        parent.style().border_widths.bottom = Some(px(6.).into());
        gpui::div()
            .size(px(64.))
            .bg(gpui::white())
            .child(parent.child(gpui::div().size(px(64.)).bg(gpui::black())))
    });
    let sample = |x, y| pixel(&pixels, side, x * side / 64, y * side / 64);
    assert_eq!(sample(9, 5), [255, 255, 255, 255]);
    assert_eq!(sample(24, 5), [0, 0, 0, 255]);
    assert_eq!(sample(9, 24), [0, 0, 0, 255]);
    assert_eq!(sample(60, 24), [0, 0, 0, 255]);
    assert_eq!(sample(63, 32), [255, 255, 255, 255]);
    assert_eq!(sample(32, 60), [255, 255, 255, 255]);
}

#[gpui::test]
fn rounded_overflow_empty_padding_edge_hides_descendants(cx: &mut gpui::TestAppContext) {
    use gpui::{ParentElement as _, Styled as _};
    let (pixels, _) = render_div_fixture(cx, || {
        let mut parent = gpui::div().size(px(64.)).rounded(px(24.)).overflow_hidden();
        parent.style().border_widths.left = Some(px(40.).into());
        parent.style().border_widths.right = Some(px(40.).into());
        gpui::div()
            .size(px(64.))
            .bg(gpui::white())
            .child(parent.child(gpui::div().size(px(64.)).bg(gpui::black())))
    });
    assert!(
        pixels
            .chunks_exact(4)
            .all(|pixel| pixel == [255, 255, 255, 255])
    );
}

/// Change only the ancestor's clip while the child's rendered output remains
/// retained. The replayed child must not bring its previous parent's clip back.
pub(super) fn retained_frames(
    cx: &mut gpui::TestAppContext,
    mut rasterize: impl FnMut(&gpui::Scene, gpui::Size<gpui::DevicePixels>) -> Vec<u8>,
) {
    use gpui::{
        AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _,
    };
    use std::{cell::Cell, rc::Rc};
    struct Child(Rc<Cell<usize>>);
    impl Render for Child {
        fn render(&mut self, _: &mut gpui::Window, _: &mut Context<Self>) -> impl IntoElement {
            self.0.set(self.0.get() + 1);
            gpui::div().size(px(64.)).bg(gpui::black())
        }
    }
    struct Parent {
        radius: f32,
        child: Entity<Child>,
    }
    impl Render for Parent {
        fn render(&mut self, _: &mut gpui::Window, _: &mut Context<Self>) -> impl IntoElement {
            gpui::div().size(px(64.)).bg(gpui::white()).child(
                gpui::div()
                    .size(px(64.))
                    .rounded(px(self.radius))
                    .overflow_hidden()
                    .child(self.child.clone()),
            )
        }
    }
    let renders = Rc::new(Cell::new(0));
    let window = cx.update(|cx| {
        let child = cx.new(|_| Child(renders.clone()));
        cx.open_window(Default::default(), |_, cx| {
            cx.new(|_| Parent { radius: 24., child })
        })
    });
    let window = cx.foreground_executor().block_test(window).unwrap();
    for radius in [24., 0., 24.] {
        window
            .update(cx, |parent, _, cx| {
                parent.radius = radius;
                cx.notify();
            })
            .unwrap();
        cx.update_window(window.into(), |_, window, cx| {
            window.draw(cx).clear(cx);
            let side = (64. * window.scale_factor()) as usize;
            let extent = gpui::size(
                gpui::DevicePixels(side as i32),
                gpui::DevicePixels(side as i32),
            );
            let pixels = rasterize(window.painted_scene(), extent);
            let corner = if radius == 0. {
                [0, 0, 0, 255]
            } else {
                [255, 255, 255, 255]
            };
            assert_eq!(pixel(&pixels, side, 1, 1), corner);
            assert_eq!(pixel(&pixels, side, side / 2, side / 2), [0, 0, 0, 255]);
        })
        .unwrap();
    }
    assert_eq!(
        renders.get(),
        1,
        "child must remain retained while ancestor clip changes"
    );
}

pub(super) fn square_fixture() -> gpui::Div {
    use gpui::{ParentElement as _, Styled as _};
    gpui::div().size(px(64.)).bg(gpui::white()).child(
        gpui::div()
            .size(px(64.))
            .rounded(px(24.))
            .overflow_hidden()
            .child(gpui::div().size(px(64.)).bg(gpui::black())),
    )
}

pub(super) fn tiled_scene(
    source: &gpui::Scene,
    extent: gpui::Size<gpui::DevicePixels>,
) -> gpui::Scene {
    let mut content = gpui::Scene::default();
    content.replay(0..source.len(), source);
    content.finish();
    let frame = gpui::LayerFrame {
        key: gpui::LayerKey(123),
        generation: 1,
        background: gpui::rgba(0xffffffff),
        tile_size: 512,
        content: content.into(),
        dirty_tiles: Vec::new(),
    };
    let coord = gpui::TileCoord { x: 0, y: 0 };
    let bounds = frame.tile_bounds(coord);
    let mask = gpui::Bounds::new(
        gpui::point(gpui::ScaledPixels(0.), gpui::ScaledPixels(0.)),
        gpui::size(
            gpui::ScaledPixels(extent.width.0 as f32),
            gpui::ScaledPixels(extent.height.0 as f32),
        ),
    );
    let mut scene = gpui::Scene::default();
    scene.insert_primitive(gpui::PolychromeSprite {
        order: 0,
        pad: 0,
        grayscale: false.into(),
        opacity: 1.,
        bounds,
        content_mask: gpui::ContentMask { bounds: mask },
        corner_radii: Default::default(),
        tile: gpui::AtlasTile {
            texture_id: gpui::layer_tile_texture_id(frame.key),
            tile_id: gpui::layer_tile_id(coord),
            padding: 0,
            bounds: gpui::Bounds::new(
                gpui::point(gpui::DevicePixels(0), gpui::DevicePixels(0)),
                gpui::size(gpui::DevicePixels(512), gpui::DevicePixels(512)),
            ),
        },
        corner_style: Default::default(),
        corner_pad: [0; 3],
    });
    scene.layers.frames.push(frame);
    scene.finish();
    scene
}

pub(super) fn sibling_fixture() -> gpui::Div {
    use gpui::{ParentElement as _, Styled as _};
    gpui::div()
        .flex()
        .flex_wrap()
        .size(px(64.))
        .bg(gpui::white())
        .children((0..64).map(|_| {
            gpui::div()
                .size(px(8.))
                .rounded(px(3.))
                .overflow_hidden()
                .child(gpui::div().size(px(8.)).bg(gpui::black()))
        }))
}

#[gpui::test]
fn rounded_overflow_many_siblings_remain_independent(cx: &mut gpui::TestAppContext) {
    let (pixels, side) = render_div_fixture(cx, sibling_fixture);
    let cell = side / 8;
    for row in 0..8 {
        for col in 0..8 {
            assert_eq!(
                pixel(&pixels, side, col * cell, row * cell),
                [255, 255, 255, 255]
            );
            assert_eq!(
                pixel(&pixels, side, col * cell + cell / 2, row * cell + cell / 2),
                [0, 0, 0, 255]
            );
        }
    }
}

/// Exercise div layout and painting before rasterizing the complete scene.
/// A square child must not cover the cutout of its rounded overflow container.
#[gpui::test]
fn rounded_overflow_clips_square_child(cx: &mut gpui::TestAppContext) {
    let (pixels, side) = render_div_fixture(cx, square_fixture);
    assert_eq!(pixel(&pixels, side, side / 2, side / 2), [0, 0, 0, 255]);
    assert_eq!(
        pixel(&pixels, side, 1, 1),
        [255, 255, 255, 255],
        "square child leaked outside rounded overflow container"
    );
}

#[gpui::test]
fn rounded_overflow_visible_preserves_square_child(cx: &mut gpui::TestAppContext) {
    use gpui::{ParentElement as _, Styled as _};

    let (pixels, side) = render_div_fixture(cx, || {
        gpui::div().size(px(64.)).bg(gpui::white()).child(
            gpui::div()
                .size(px(64.))
                .rounded(px(24.))
                .child(gpui::div().size(px(64.)).bg(gpui::black())),
        )
    });
    assert_eq!(pixel(&pixels, side, 1, 1), [0, 0, 0, 255]);
}

/// The regression in zed#37480: an inset rectangular clip must not inherit
/// the radius of its parent. Its own corner lies inside the parent's shape.
#[gpui::test]
fn rounded_overflow_does_not_round_inset_child(cx: &mut gpui::TestAppContext) {
    use gpui::{ParentElement as _, Styled as _};

    let (pixels, side) = render_div_fixture(cx, || {
        gpui::div().size(px(64.)).bg(gpui::white()).child(
            gpui::div()
                .size(px(64.))
                .rounded(px(24.))
                .overflow_hidden()
                .p(px(16.))
                .child(
                    gpui::div()
                        .size(px(32.))
                        .overflow_hidden()
                        .child(gpui::div().size(px(32.)).bg(gpui::black())),
                ),
        )
    });
    let inset = side / 4;
    assert_eq!(
        pixel(&pixels, side, inset + 1, inset + 1),
        [0, 0, 0, 255],
        "inset child acquired its ancestor's rounded corner"
    );
}

/// Cropping a tall rounded container must not move its bottom corners up
/// to the bottom edge of the shorter rectangular ancestor.
#[gpui::test]
fn rounded_overflow_cropped_child_keeps_original_corners(cx: &mut gpui::TestAppContext) {
    use gpui::{ParentElement as _, Styled as _};

    let (pixels, side) = render_div_fixture(cx, || {
        gpui::div().size(px(64.)).bg(gpui::white()).child(
            gpui::div().w(px(64.)).h(px(32.)).overflow_hidden().child(
                gpui::div()
                    .w(px(64.))
                    .min_h(px(128.))
                    .rounded(px(24.))
                    .overflow_hidden()
                    .child(gpui::div().w(px(64.)).min_h(px(128.)).bg(gpui::black())),
            ),
        )
    });
    assert_eq!(
        pixel(&pixels, side, 1, side / 2 - 2),
        [0, 0, 0, 255],
        "ancestor clipping moved the child's bottom rounded corner"
    );
    assert_eq!(pixel(&pixels, side, 1, side / 2 + 2), [255, 255, 255, 255]);
    assert_eq!(pixel(&pixels, side, 1, 1), [255, 255, 255, 255]);
}

/// These siblings overlap, but their rounded masks belong to separate
/// branches. The later sibling cannot mask away the earlier one's pixels.
#[gpui::test]
fn rounded_overflow_overlapping_siblings_keep_independent_clips(cx: &mut gpui::TestAppContext) {
    use gpui::{ParentElement as _, Styled as _};

    let (pixels, side) = render_div_fixture(cx, || {
        gpui::div()
            .relative()
            .size(px(64.))
            .bg(gpui::white())
            .child(
                gpui::div()
                    .absolute()
                    .size(px(48.))
                    .rounded(px(16.))
                    .overflow_hidden()
                    .child(gpui::div().size(px(48.)).bg(gpui::red())),
            )
            .child(
                gpui::div()
                    .absolute()
                    .left(px(24.))
                    .top(px(16.))
                    .size(px(32.))
                    .rounded(px(12.))
                    .overflow_hidden()
                    .child(gpui::div().size(px(32.)).bg(gpui::black())),
            )
    });
    assert_eq!(pixel(&pixels, side, side / 2, side / 2), [0, 0, 0, 255]);
    let exposed = pixel(&pixels, side, side * 3 / 8 + 1, side / 4 + 1);
    assert!(
        exposed[0] > 200 && exposed[1] < 100 && exposed[2] < 100 && exposed[3] == 255,
        "later sibling's corner must reveal the earlier red sibling: {exposed:?}"
    );
    assert_eq!(pixel(&pixels, side, 1, 1), [255, 255, 255, 255]);
}

pub(super) fn render_with(
    cx: &mut gpui::TestAppContext,
    build: fn() -> gpui::Div,
    mut rasterize: impl FnMut(&gpui::Scene, gpui::Size<gpui::DevicePixels>) -> Vec<u8>,
) -> (Vec<u8>, usize) {
    use gpui::{AppContext as _, Context, IntoElement, Render};

    struct View(fn() -> gpui::Div);
    impl Render for View {
        fn render(&mut self, _: &mut gpui::Window, _: &mut Context<Self>) -> impl IntoElement {
            (self.0)()
        }
    }
    let window = cx.update(|cx| {
        cx.open_window(Default::default(), move |_, cx| {
            cx.new(move |_| View(build))
        })
    });
    let window = cx.foreground_executor().block_test(window).unwrap();
    window
        .update(cx, |_, window, cx| {
            window.draw(cx).clear(cx);
            let side = (64. * window.scale_factor()) as usize;
            let size = gpui::size(
                gpui::DevicePixels(side as i32),
                gpui::DevicePixels(side as i32),
            );
            (rasterize(window.painted_scene(), size), side)
        })
        .unwrap()
}

#[gpui::test]
fn rounded_overflow_identical_nested_clips_do_not_darken_edges(cx: &mut gpui::TestAppContext) {
    use gpui::{ParentElement as _, Styled as _};

    let (single, side) = render_div_fixture(cx, || {
        gpui::div().size(px(64.)).bg(gpui::white()).child(
            gpui::div()
                .size(px(64.))
                .rounded(px(24.))
                .overflow_hidden()
                .child(gpui::div().size(px(64.)).bg(gpui::black())),
        )
    });
    let (nested, _) = render_div_fixture(cx, || {
        gpui::div().size(px(64.)).bg(gpui::white()).child(
            gpui::div()
                .size(px(64.))
                .rounded(px(24.))
                .overflow_hidden()
                .child(
                    gpui::div()
                        .size(px(64.))
                        .rounded(px(24.))
                        .overflow_hidden()
                        .child(gpui::div().size(px(64.)).bg(gpui::black())),
                ),
        )
    });
    assert_same_pixels(&nested, &single, side);
}

#[gpui::test]
fn rounded_overflow_clips_paths(cx: &mut gpui::TestAppContext) {
    use gpui::{ParentElement as _, Styled as _};

    let (pixels, side) = render_div_fixture(cx, || {
        gpui::div().size(px(64.)).bg(gpui::white()).child(
            gpui::div()
                .size(px(64.))
                .rounded(px(24.))
                .overflow_hidden()
                .child(
                    gpui::canvas(
                        |_, _, _| (),
                        |bounds, (), window, _| {
                            let mut path = gpui::PathBuilder::fill();
                            path.move_to(bounds.origin);
                            path.line_to(bounds.top_right());
                            path.line_to(bounds.bottom_right());
                            path.line_to(bounds.bottom_left());
                            path.line_to(bounds.origin);
                            window.paint_path(path.build().expect("path"), gpui::black());
                        },
                    )
                    .size(px(64.)),
                ),
        )
    });
    assert_eq!(pixel(&pixels, side, side / 2, side / 2), [0, 0, 0, 255]);
    assert_eq!(pixel(&pixels, side, 1, 1), [255, 255, 255, 255]);
}

/// Disjoint path batches may share one intermediate rasterization group.
/// A clip mask drawn between them must not overwrite the later path's pixels
/// or leave that later path under the child's clip.
#[gpui::test]
fn rounded_overflow_between_path_batches_restores_path_pixels(cx: &mut gpui::TestAppContext) {
    use gpui::{ParentElement as _, Styled as _};

    let (pixels, side) = render_div_fixture(cx, || {
        gpui::div()
            .relative()
            .size(px(64.))
            .bg(gpui::white())
            .child(
                gpui::canvas(
                    |_, _, _| (),
                    |bounds, (), window, _| {
                        let start = bounds.origin;
                        let mut path = gpui::PathBuilder::fill();
                        path.move_to(start);
                        path.line_to(start + gpui::point(px(16.), px(0.)));
                        path.line_to(start + gpui::point(px(16.), px(16.)));
                        path.line_to(start + gpui::point(px(0.), px(16.)));
                        path.line_to(start);
                        window.paint_path(path.build().expect("path"), gpui::rgb(0xff0000));
                    },
                )
                .absolute()
                .size(px(64.)),
            )
            .child(
                gpui::div()
                    .absolute()
                    .size(px(64.))
                    .rounded(px(24.))
                    .overflow_hidden()
                    .child(gpui::div().size(px(64.)).bg(gpui::black())),
            )
            .child(
                gpui::canvas(
                    |_, _, _| (),
                    |bounds, (), window, _| {
                        let start = bounds.origin + gpui::point(px(48.), px(0.));
                        let mut path = gpui::PathBuilder::fill();
                        path.move_to(start);
                        path.line_to(start + gpui::point(px(16.), px(0.)));
                        path.line_to(start + gpui::point(px(16.), px(16.)));
                        path.line_to(start + gpui::point(px(0.), px(16.)));
                        path.line_to(start);
                        window.paint_path(path.build().expect("path"), gpui::rgb(0x00ff00));
                    },
                )
                .absolute()
                .size(px(64.)),
            )
    });
    assert_eq!(pixel(&pixels, side, 1, 1), [255, 0, 0, 255]);
    assert_eq!(pixel(&pixels, side, side - 2, 1), [0, 255, 0, 255]);
    assert_eq!(pixel(&pixels, side, side / 2, side / 2), [0, 0, 0, 255]);
}

/// A continuous corner (SwiftUI's `RoundedRectangle` default) leaves each edge
/// earlier than a circular corner of the same radius and reaches a little
/// further into the corner on the diagonal. These draw a black 64 by 64 square
/// with a 16 radius on white, as a fill, a border, a sharp shadow and an
/// overflow clip, and compare every top-left corner pixel's coverage with the
/// shape `CornerStyle::continuous_corner` describes.
mod continuous_corners {
    use super::{pixel, render_div_fixture};
    use gpui::{BoxShadow, CornerStyle, Div, ParentElement as _, Styled as _, px};

    const RADIUS: f32 = 16.;

    fn square(style: CornerStyle) -> Div {
        gpui::div()
            .size(px(64.))
            .rounded(px(RADIUS))
            .corner_style(style)
    }

    fn on_white(child: Div) -> Div {
        gpui::div().size(px(64.)).bg(gpui::white()).child(child)
    }

    fn fill(style: CornerStyle) -> Div {
        on_white(square(style).bg(gpui::black()))
    }

    fn border(style: CornerStyle) -> Div {
        on_white(square(style).border(px(4.)).border_color(gpui::black()))
    }

    fn shadow(style: CornerStyle) -> Div {
        on_white(square(style).shadow(vec![BoxShadow {
            color: gpui::black(),
            offset: Default::default(),
            blur_radius: px(0.),
            spread_radius: px(0.),
            inset: false,
        }]))
    }

    fn clip(style: CornerStyle) -> Div {
        on_white(
            square(style)
                .overflow_hidden()
                .child(gpui::div().size(px(64.)).bg(gpui::black())),
        )
    }

    /// The signed distance, in device pixels, from a pixel center `offset`
    /// from the square's top-left corner to its edge: negative inside.
    fn expected_distance(style: CornerStyle, offset: (f32, f32), radius: f32, half: f32) -> f32 {
        let (extent, exponent) = match style {
            CornerStyle::Circular => (radius, 2.),
            CornerStyle::Continuous => CornerStyle::continuous_corner(radius, half),
        };
        let (x, y) = (extent - offset.0, extent - offset.1);
        if x <= 0. || y <= 0. {
            return (x - extent).max(y - extent);
        }
        let (u, v) = (x / extent, y / extent);
        let norm = (u.powf(exponent) + v.powf(exponent)).powf(1. / exponent);
        let gradient = |value: f32| (value / norm).powf(exponent - 1.) / extent;
        (norm - 1.) / gradient(u).hypot(gradient(v))
    }

    /// How far each corner pixel's coverage is from the expected shape's, and
    /// the coverage at two pixels that tell the styles apart.
    fn measure(pixels: &[u8], side: usize, style: CornerStyle) -> (f32, f32, f32) {
        let scale = side as f32 / 64.;
        let radius = RADIUS * scale;
        let coverage = |x: usize, y: usize| 1. - pixel(pixels, side, x, y)[0] as f32 / 255.;
        let mut worst: f32 = 0.;
        let reach = (radius * 1.5) as usize;
        for y in 0..reach {
            for x in 0..reach {
                let center = (x as f32 + 0.5, y as f32 + 0.5);
                // Only the outer edge: a border's inner edge and the square's
                // other corners are measured elsewhere.
                let distance = expected_distance(style, center, radius, side as f32 / 2.);
                if distance < -1.5 {
                    continue;
                }
                let expected = (0.5 - distance).clamp(0., 1.);
                worst = worst.max((coverage(x, y) - expected).abs());
            }
        }
        let tangent = (radius * 0.8) as usize;
        let diagonal = (radius * 0.28).round() as usize;
        (worst, coverage(tangent, 0), coverage(diagonal, diagonal))
    }

    fn check(cx: &mut gpui::TestAppContext, circular: fn() -> Div, continuous: fn() -> Div) {
        let (pixels, side) = render_div_fixture(cx, circular);
        let (worst, circular_tangent, circular_diagonal) =
            measure(&pixels, side, CornerStyle::Circular);
        assert!(worst < 0.1, "circular corner differs by {worst}");
        let (pixels, side) = render_div_fixture(cx, continuous);
        let (worst, tangent, diagonal) = measure(&pixels, side, CornerStyle::Continuous);
        assert!(worst < 0.1, "continuous corner differs by {worst}");
        assert!(
            tangent < circular_tangent - 0.1,
            "a continuous corner leaves the edge earlier: {tangent} vs {circular_tangent}"
        );
        assert!(
            diagonal > circular_diagonal + 0.02,
            "a continuous corner reaches further on the diagonal: {diagonal} vs {circular_diagonal}"
        );
    }

    #[gpui::test]
    fn continuous_corners_fill(cx: &mut gpui::TestAppContext) {
        check(
            cx,
            || fill(CornerStyle::Circular),
            || fill(CornerStyle::Continuous),
        );
    }

    #[gpui::test]
    fn continuous_corners_border(cx: &mut gpui::TestAppContext) {
        check(
            cx,
            || border(CornerStyle::Circular),
            || border(CornerStyle::Continuous),
        );
    }

    #[gpui::test]
    fn continuous_corners_sharp_shadow(cx: &mut gpui::TestAppContext) {
        check(
            cx,
            || shadow(CornerStyle::Circular),
            || shadow(CornerStyle::Continuous),
        );
    }

    /// The corner radius and blur of [`blurred`], in points. A large radius
    /// and a small blur keep the two corners' shadows apart by more than the
    /// shader's blur approximation is off by.
    const BLURRED_RADIUS: f32 = 28.;

    /// A blurred shadow of `TENTHS` tenths of a point.
    fn blurred<const TENTHS: u32>(style: CornerStyle) -> Div {
        on_white(
            gpui::div()
                .size(px(64.))
                .rounded(px(BLURRED_RADIUS))
                .corner_style(style)
                .shadow(vec![BoxShadow {
                    color: gpui::black(),
                    offset: Default::default(),
                    blur_radius: px(TENTHS as f32 / 10.),
                    spread_radius: px(0.),
                    inset: false,
                }]),
        )
    }

    /// The exact blurred shadow's coverage at each pixel center within
    /// `reach` of the top-left corner: the square's shape, sampled every half
    /// pixel, convolved with a Gaussian of `sigma`.
    fn blurred_reference(style: CornerStyle, side: usize, reach: usize, sigma: f32) -> Vec<f32> {
        let radius = BLURRED_RADIUS * side as f32 / 64.;
        let step = 0.5;
        let kernel = (sigma * 4. / step).ceil() as isize;
        let lo = -(kernel as f32) * step;
        let cells = ((reach as f32 - 2. * lo) / step).ceil() as usize + 1;
        let inside = (0..cells * cells)
            .map(|index| {
                let x = lo + (index % cells) as f32 * step + step / 2.;
                let y = lo + (index / cells) as f32 * step + step / 2.;
                let distance = expected_distance(style, (x, y), radius, side as f32 / 2.);
                if distance < 0. && x >= 0. && y >= 0. {
                    1.
                } else {
                    0.
                }
            })
            .collect::<Vec<f32>>();
        let weights = (-kernel..=kernel)
            .map(|offset| {
                let at = offset as f32 * step;
                (-(at * at) / (2. * sigma * sigma)).exp()
            })
            .collect::<Vec<f32>>();
        let total = weights.iter().sum::<f32>().powi(2);
        let mut coverage = Vec::with_capacity(reach * reach);
        for py in 0..reach {
            for px in 0..reach {
                // The cell whose center is this pixel's center.
                let cx = ((px as f32 + 0.5 - lo - step / 2.) / step).round() as isize;
                let cy = ((py as f32 + 0.5 - lo - step / 2.) / step).round() as isize;
                let mut sum = 0.;
                for (j, wy) in weights.iter().enumerate() {
                    let row = (cy + j as isize - kernel) as usize * cells;
                    for (i, wx) in weights.iter().enumerate() {
                        sum += wx * wy * inside[row + (cx + i as isize - kernel) as usize];
                    }
                }
                coverage.push(sum / total);
            }
        }
        coverage
    }

    /// A blurred shadow follows its shape's corner too. The shader blurs with
    /// Levien's approximation, a few percent off the exact Gaussian for either
    /// style, so the test compares the two styles' shadows: how the continuous
    /// shadow differs from the circular one must match how the exact blurs of
    /// the two shapes differ, in direction (correlation) and size (slope). A
    /// continuous shadow drawn with a circular corner has no difference and
    /// fails both.
    /// How the two styles' blurred shadows compare with the exact blurs of
    /// their shapes: the largest difference between the exact blurs, how the
    /// drawn difference correlates with it and its slope, and each style's
    /// largest error.
    struct BlurredShadows {
        gap: f32,
        correlation: f32,
        slope: f32,
        circular_error: f32,
        continuous_error: f32,
    }

    fn blurred_shadows(
        cx: &mut gpui::TestAppContext,
        blur: f32,
        circular: fn() -> Div,
        continuous: fn() -> Div,
    ) -> BlurredShadows {
        let (circular, side) = render_div_fixture(cx, circular);
        let (continuous, _) = render_div_fixture(cx, continuous);
        let scale = side as f32 / 64.;
        let reach = (BLURRED_RADIUS * scale * 1.2) as usize;
        let sigma = blur * scale;
        let coverage =
            |pixels: &[u8], x: usize, y: usize| 1. - pixel(pixels, side, x, y)[0] as f32 / 255.;
        let exact_circular = blurred_reference(CornerStyle::Circular, side, reach, sigma);
        let exact_continuous = blurred_reference(CornerStyle::Continuous, side, reach, sigma);
        let (mut cross, mut exact_energy, mut drawn_energy) = (0f32, 0f32, 0f32);
        let mut result = BlurredShadows {
            gap: 0.,
            correlation: 0.,
            slope: 0.,
            circular_error: 0.,
            continuous_error: 0.,
        };
        for y in 0..reach {
            for x in 0..reach {
                let at = y * reach + x;
                let (circular, continuous) =
                    (coverage(&circular, x, y), coverage(&continuous, x, y));
                let drawn = continuous - circular;
                let exact = exact_continuous[at] - exact_circular[at];
                cross += drawn * exact;
                exact_energy += exact * exact;
                drawn_energy += drawn * drawn;
                result.gap = result.gap.max(exact.abs());
                result.circular_error = result
                    .circular_error
                    .max((circular - exact_circular[at]).abs());
                result.continuous_error = result
                    .continuous_error
                    .max((continuous - exact_continuous[at]).abs());
            }
        }
        result.correlation = cross / (exact_energy * drawn_energy).sqrt().max(f32::EPSILON);
        result.slope = cross / exact_energy;
        eprintln!(
            "blur {blur}: gap {}, correlation {}, slope {}, circular off by {}, continuous off by {}",
            result.gap,
            result.correlation,
            result.slope,
            result.circular_error,
            result.continuous_error
        );
        result
    }

    /// A blurred shadow follows its shape's corner too. The shader blurs with
    /// Levien's approximation, a few percent off the exact Gaussian for either
    /// style, so at a small blur, where the two corners' shadows are far
    /// enough apart, the test compares the two styles' shadows: how the
    /// continuous shadow differs from the circular one must match how the
    /// exact blurs of the two shapes differ, in direction (correlation) and
    /// size (slope). A continuous shadow drawn with a circular corner has no
    /// difference and fails. At every blur, the continuous shadow is as near
    /// its exact blur as the circular one is to its own.
    #[gpui::test]
    fn continuous_corners_blurred_shadow(cx: &mut gpui::TestAppContext) {
        let small = blurred_shadows(
            cx,
            0.5,
            || blurred::<5>(CornerStyle::Circular),
            || blurred::<5>(CornerStyle::Continuous),
        );
        assert!(
            small.gap > 0.1,
            "the exact blurs barely differ: {}",
            small.gap
        );
        assert!(
            small.correlation > 0.9,
            "the continuous shadow doesn't differ from the circular one as the shapes' blurs do: correlation {}",
            small.correlation
        );
        assert!(
            (0.75..1.25).contains(&small.slope),
            "the continuous shadow differs from the circular one by {} times what the shapes' blurs do",
            small.slope
        );
        let sweep = [
            small,
            blurred_shadows(
                cx,
                2.,
                || blurred::<20>(CornerStyle::Circular),
                || blurred::<20>(CornerStyle::Continuous),
            ),
            blurred_shadows(
                cx,
                8.,
                || blurred::<80>(CornerStyle::Circular),
                || blurred::<80>(CornerStyle::Continuous),
            ),
            blurred_shadows(
                cx,
                4.,
                || blurred::<40>(CornerStyle::Circular),
                || blurred::<40>(CornerStyle::Continuous),
            ),
            blurred_shadows(
                cx,
                16.,
                || blurred::<160>(CornerStyle::Circular),
                || blurred::<160>(CornerStyle::Continuous),
            ),
        ];
        for shadows in sweep {
            assert!(
                shadows.continuous_error < shadows.circular_error + 0.01,
                "a continuous shadow is off its exact blur by {}, the circular one by {}",
                shadows.continuous_error,
                shadows.circular_error
            );
        }
    }

    #[gpui::test]
    fn continuous_corners_overflow_clip(cx: &mut gpui::TestAppContext) {
        check(
            cx,
            || clip(CornerStyle::Circular),
            || clip(CornerStyle::Continuous),
        );
    }
}
