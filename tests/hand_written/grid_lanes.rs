use taffy::prelude::*;
use taffy::{
    AbsoluteAxis, DetailedLayoutInfo, Direction, GridPlacement, GridTemplateArea, GridTemplateAreas, Overflow, Point,
};

/// `repeat(auto-fit, ...)` collapses empty tracks per CSS Grid 3 §2.5.1 and skips collapsed tracks during placement.
#[test]
fn auto_fit_collapses_empty_tracks() {
    // 1 auto item in 4 auto-fit tracks -> 3 empty tracks collapse, remaining 1fr track takes full 200px.
    let mut tree: TaffyTree<()> = TaffyTree::new();
    let child = tree.new_leaf(Style { size: Size { width: auto(), height: length(20.0) }, ..Style::DEFAULT }).unwrap();
    let root = tree
        .new_with_children(
            Style {
                display: Display::GridLanes,
                size: Size { width: length(200.0), height: auto() },
                grid_template_columns: vec![repeat(RepetitionCount::AutoFit, vec![minmax(length(50.0), fr(1.0))])],
                fit_tolerance: length(0.0),
                ..Style::DEFAULT
            },
            &[child],
        )
        .unwrap();
    tree.compute_layout(root, Size::MAX_CONTENT).unwrap();
    let child_layout = tree.layout(child).unwrap();
    assert_eq!(child_layout.location, Point { x: 0.0, y: 0.0 });
    assert_eq!(child_layout.size, Size { width: 200.0, height: 20.0 });

    // Definite item in track 0 (100px tall) + 2 auto items (20px tall) in 4 auto-fit tracks:
    // auto_span_sum = 2 opens tracks 0 and 1; tracks 2 and 3 collapse -> 100px 100px 0px 0px.
    // Both auto items skip collapsed tracks 2 and 3 and stack in track 1.
    let mut tree: TaffyTree<()> = TaffyTree::new();
    let a = tree
        .new_leaf(Style { grid_column: line(1), size: Size { width: auto(), height: length(100.0) }, ..Style::DEFAULT })
        .unwrap();
    let b = tree.new_leaf(Style { size: Size { width: auto(), height: length(20.0) }, ..Style::DEFAULT }).unwrap();
    let c = tree.new_leaf(Style { size: Size { width: auto(), height: length(20.0) }, ..Style::DEFAULT }).unwrap();
    let root = tree
        .new_with_children(
            Style {
                display: Display::GridLanes,
                size: Size { width: length(200.0), height: auto() },
                grid_template_columns: vec![repeat(RepetitionCount::AutoFit, vec![minmax(length(50.0), fr(1.0))])],
                fit_tolerance: length(0.0),
                ..Style::DEFAULT
            },
            &[a, b, c],
        )
        .unwrap();
    tree.compute_layout(root, Size::MAX_CONTENT).unwrap();
    assert_eq!(tree.layout(a).unwrap().size, Size { width: 100.0, height: 100.0 });
    assert_eq!(tree.layout(b).unwrap().location, Point { x: 100.0, y: 0.0 });
    assert_eq!(tree.layout(b).unwrap().size, Size { width: 100.0, height: 20.0 });
    assert_eq!(tree.layout(c).unwrap().location, Point { x: 100.0, y: 20.0 });
    assert_eq!(tree.layout(c).unwrap().size, Size { width: 100.0, height: 20.0 });

    // Definite item in track 2 (col 3) + 1 auto item in 4 auto-fit tracks:
    // tracks 0 and 2 stay open (100px each); tracks 1 and 3 collapse.
    let mut tree: TaffyTree<()> = TaffyTree::new();
    let a = tree
        .new_leaf(Style { grid_column: line(3), size: Size { width: auto(), height: length(20.0) }, ..Style::DEFAULT })
        .unwrap();
    let b = tree.new_leaf(Style { size: Size { width: auto(), height: length(20.0) }, ..Style::DEFAULT }).unwrap();
    let root = tree
        .new_with_children(
            Style {
                display: Display::GridLanes,
                size: Size { width: length(200.0), height: auto() },
                grid_template_columns: vec![repeat(RepetitionCount::AutoFit, vec![minmax(length(50.0), fr(1.0))])],
                fit_tolerance: length(0.0),
                ..Style::DEFAULT
            },
            &[a, b],
        )
        .unwrap();
    tree.compute_layout(root, Size::MAX_CONTENT).unwrap();
    assert_eq!(tree.layout(b).unwrap().location, Point { x: 0.0, y: 0.0 });
    assert_eq!(tree.layout(b).unwrap().size, Size { width: 100.0, height: 20.0 });
    assert_eq!(tree.layout(a).unwrap().location, Point { x: 100.0, y: 0.0 });
    assert_eq!(tree.layout(a).unwrap().size, Size { width: 100.0, height: 20.0 });
}

/// Auto-placed items whose span exceeds the explicit track count create positive implicit tracks
/// instead of being clamped to the explicit track count.
#[test]
fn auto_placed_span_creates_implicit_tracks() {
    let mut tree: TaffyTree<()> = TaffyTree::new();
    let child = tree
        .new_leaf(Style {
            grid_column: Line { start: span(4), end: auto() },
            size: Size { width: auto(), height: length(20.0) },
            ..Style::DEFAULT
        })
        .unwrap();
    let root = tree
        .new_with_children(
            Style {
                display: Display::GridLanes,
                grid_template_columns: vec![length(50.0), length(50.0)],
                grid_auto_columns: vec![length(30.0)],
                fit_tolerance: length(0.0),
                ..Style::DEFAULT
            },
            &[child],
        )
        .unwrap();
    tree.compute_layout(root, Size::MAX_CONTENT).unwrap();
    assert_eq!(tree.layout(root).unwrap().size, Size { width: 160.0, height: 20.0 });
    assert_eq!(tree.layout(child).unwrap().size, Size { width: 160.0, height: 20.0 });
}

/// In RTL `row` grid-lanes scroll containers, Taffy puts the vertical scrollbar gutter on the
/// physical left edge, so items stacking from the physical right edge are not shifted left by it.
#[test]
fn rtl_row_scrollbar_gutter_does_not_shift_right_origin() {
    let mut tree: TaffyTree<()> = TaffyTree::new();
    let child =
        tree.new_leaf(Style { size: Size { width: length(40.0), height: length(20.0) }, ..Style::DEFAULT }).unwrap();
    let root = tree
        .new_with_children(
            Style {
                display: Display::GridLanes,
                grid_lanes_direction: GridLanesDirection::Row,
                direction: Direction::Rtl,
                overflow: Point { x: Overflow::Visible, y: Overflow::Scroll },
                scrollbar_width: 15.0,
                size: Size { width: length(200.0), height: length(50.0) },
                grid_template_rows: vec![length(50.0)],
                fit_tolerance: length(0.0),
                ..Style::DEFAULT
            },
            &[child],
        )
        .unwrap();
    tree.compute_layout(root, Size::MAX_CONTENT).unwrap();
    assert_eq!(tree.layout(child).unwrap().location, Point { x: 160.0, y: 0.0 });
}

/// An empty Grid Lanes container with `grid-template-columns: none` does not create a phantom implicit track.
#[test]
fn empty_container_creates_no_phantom_track() {
    let mut tree: TaffyTree<()> = TaffyTree::new();
    let hidden = tree
        .new_leaf(Style {
            display: Display::None,
            size: Size { width: length(40.0), height: length(20.0) },
            ..Style::DEFAULT
        })
        .unwrap();
    let root = tree
        .new_with_children(
            Style {
                display: Display::GridLanes,
                grid_auto_columns: vec![length(80.0)],
                fit_tolerance: length(0.0),
                ..Style::DEFAULT
            },
            &[hidden],
        )
        .unwrap();
    tree.compute_layout(root, Size::MAX_CONTENT).unwrap();
    assert_eq!(tree.layout(root).unwrap().size, Size { width: 0.0, height: 0.0 });
}

/// `Layout::order` reflects document order even when auto-placed items precede definitely placed items.
#[test]
fn layout_order_follows_document_order() {
    let mut tree: TaffyTree<()> = TaffyTree::new();
    let auto_item =
        tree.new_leaf(Style { size: Size { width: auto(), height: length(20.0) }, ..Style::DEFAULT }).unwrap();
    let definite_item = tree
        .new_leaf(Style { grid_column: line(2), size: Size { width: auto(), height: length(20.0) }, ..Style::DEFAULT })
        .unwrap();
    let root = tree
        .new_with_children(
            Style {
                display: Display::GridLanes,
                size: Size { width: length(100.0), height: auto() },
                grid_template_columns: vec![length(50.0), length(50.0)],
                fit_tolerance: length(0.0),
                ..Style::DEFAULT
            },
            &[auto_item, definite_item],
        )
        .unwrap();
    tree.compute_layout(root, Size::MAX_CONTENT).unwrap();
    assert_eq!(tree.layout(auto_item).unwrap().order, 0);
    assert_eq!(tree.layout(definite_item).unwrap().order, 1);
}

/// Second track-sizing pass for indefinite grid-axis containers with percentage tracks keeps virtual
/// items alive instead of panicking or corrupting real auto items, and recomputes their minimum
/// contributions once percentages resolve.
#[test]
fn second_pass_percentage_tracks_does_not_panic() {
    let mut tree: TaffyTree<()> = TaffyTree::new();
    let child =
        tree.new_leaf(Style { size: Size { width: length(80.0), height: length(20.0) }, ..Style::DEFAULT }).unwrap();
    let root = tree
        .new_with_children(
            Style {
                display: Display::GridLanes,
                grid_template_columns: vec![percent(0.5), percent(0.5)],
                fit_tolerance: length(0.0),
                ..Style::DEFAULT
            },
            &[child],
        )
        .unwrap();
    tree.compute_layout(root, Size::MAX_CONTENT).unwrap();
    assert_eq!(tree.layout(root).unwrap().size, Size { width: 160.0, height: 20.0 });
    assert_eq!(tree.layout(child).unwrap().size, Size { width: 80.0, height: 20.0 });
}

/// `ContentMinimum` aggregation across auto items in a span group must not mix one item's content
/// contribution with another item's margin.
#[test]
fn content_minimum_does_not_mix_across_items() {
    let mut tree: TaffyTree<f32> = TaffyTree::new();
    let wide = tree
        .new_leaf_with_context(Style { size: Size { width: auto(), height: length(20.0) }, ..Style::DEFAULT }, 100.0)
        .unwrap();
    let margined = tree
        .new_leaf_with_context(
            Style {
                margin: Rect { left: length(25.0), right: length(25.0), top: zero(), bottom: zero() },
                size: Size { width: auto(), height: length(20.0) },
                ..Style::DEFAULT
            },
            10.0,
        )
        .unwrap();
    let root = tree
        .new_with_children(
            Style {
                display: Display::GridLanes,
                size: Size { width: length(100.0), height: auto() },
                grid_template_columns: vec![minmax(auto(), fr(1.0))],
                fit_tolerance: length(0.0),
                ..Style::DEFAULT
            },
            &[wide, margined],
        )
        .unwrap();
    tree.compute_layout_with_measure(root, Size::MAX_CONTENT, |inputs, _node_id, node_context, _style| {
        let intrinsic_w = node_context.copied().unwrap_or(0.0);
        taffy::LayoutOutput::from_outer_size(Size {
            width: inputs.known_dimensions.width.unwrap_or(intrinsic_w),
            height: inputs.known_dimensions.height.unwrap_or(20.0),
        })
    })
    .unwrap();
    assert_eq!(tree.layout(wide).unwrap().size.width, 100.0);
    assert_eq!(tree.layout(margined).unwrap().size.width, 50.0);
}

/// Under an indefinite grid-axis size, flexible tracks like `minmax(0px, 1fr)` still need virtual
/// items so auto-placed items drive the flex factor sizing.
#[test]
fn minmax_zero_fr_creates_virtual_items_under_indefinite_size() {
    let mut tree: TaffyTree<()> = TaffyTree::new();
    let child =
        tree.new_leaf(Style { size: Size { width: length(100.0), height: length(20.0) }, ..Style::DEFAULT }).unwrap();
    let root = tree
        .new_with_children(
            Style {
                display: Display::GridLanes,
                grid_template_columns: vec![minmax(length(0.0), fr(1.0)), minmax(length(0.0), fr(2.0))],
                fit_tolerance: length(0.0),
                ..Style::DEFAULT
            },
            &[child],
        )
        .unwrap();
    tree.compute_layout(root, Size::MAX_CONTENT).unwrap();
    assert_eq!(tree.layout(root).unwrap().size, Size { width: 300.0, height: 20.0 });
}

/// In `row` direction with a definite container width, auto-placed items resolve percentage vertical
/// padding and margins against that width when contributing to intrinsic row tracks.
#[test]
fn row_auto_tracks_resolve_percentage_padding_and_margin() {
    let mut tree: TaffyTree<()> = TaffyTree::new();
    let child = tree
        .new_leaf(Style {
            box_sizing: BoxSizing::ContentBox,
            padding: Rect { top: percent(0.1), bottom: zero(), left: zero(), right: zero() },
            margin: Rect { top: percent(0.1), bottom: zero(), left: zero(), right: zero() },
            size: Size { width: length(50.0), height: length(20.0) },
            ..Style::DEFAULT
        })
        .unwrap();
    let root = tree
        .new_with_children(
            Style {
                display: Display::GridLanes,
                grid_lanes_direction: GridLanesDirection::Row,
                size: Size { width: length(200.0), height: auto() },
                grid_template_rows: vec![auto()],
                fit_tolerance: length(0.0),
                ..Style::DEFAULT
            },
            &[child],
        )
        .unwrap();
    tree.compute_layout(root, Size::MAX_CONTENT).unwrap();
    assert_eq!(tree.layout(root).unwrap().size, Size { width: 200.0, height: 60.0 });
    assert_eq!(tree.layout(child).unwrap().size, Size { width: 50.0, height: 40.0 });
}

/// Dense multi-span backfill overlapping a skipped space in one track and the open end of an
/// adjacent track must advance that open-end track's running position so later items do not overlap.
#[test]
fn dense_multi_span_backfill_updates_open_end_running_position() {
    let mut tree: TaffyTree<()> = TaffyTree::new();
    let item1 = tree
        .new_leaf(Style {
            grid_column: Line { start: line(1), end: auto() },
            size: Size { width: auto(), height: length(60.0) },
            ..Style::DEFAULT
        })
        .unwrap();
    let item2 = tree
        .new_leaf(Style {
            grid_column: Line { start: line(2), end: auto() },
            size: Size { width: auto(), height: length(20.0) },
            ..Style::DEFAULT
        })
        .unwrap();
    let item3 = tree
        .new_leaf(Style {
            grid_column: Line { start: line(1), end: span(2) },
            size: Size { width: auto(), height: length(20.0) },
            ..Style::DEFAULT
        })
        .unwrap();
    // Backfills into track 2's skipped space (20..60) + track 3's open end (0..inf) at y=20..50.
    let item4 = tree
        .new_leaf(Style {
            grid_column: Line { start: auto(), end: span(2) },
            size: Size { width: auto(), height: length(30.0) },
            ..Style::DEFAULT
        })
        .unwrap();
    // Must not overlap item4 at y=20..50 in track 3.
    let item5 = tree.new_leaf(Style { size: Size { width: auto(), height: length(30.0) }, ..Style::DEFAULT }).unwrap();
    let root = tree
        .new_with_children(
            Style {
                display: Display::GridLanes,
                grid_auto_flow: GridAutoFlow::RowDense,
                size: Size { width: length(150.0), height: auto() },
                grid_template_columns: vec![length(50.0), length(50.0), length(50.0)],
                fit_tolerance: length(0.0),
                ..Style::DEFAULT
            },
            &[item1, item2, item3, item4, item5],
        )
        .unwrap();
    tree.compute_layout(root, Size::MAX_CONTENT).unwrap();
    assert_eq!(tree.layout(item4).unwrap().location, Point { x: 50.0, y: 20.0 });
    assert_eq!(tree.layout(item5).unwrap().location, Point { x: 100.0, y: 50.0 });
}

/// Regression test matching WPT `column-dense-packing-multi-span-012`: dense backfill across open
/// tracks splits them and updates running positions for subsequent definite and auto items.
#[test]
fn dense_multi_span_open_track_split_wpt_012() {
    let mut tree: TaffyTree<()> = TaffyTree::new();
    let mut leaf = |h: f32, w: Dimension, col: Line<GridPlacement>| {
        tree.new_leaf(Style { grid_column: col, size: Size { width: w, height: length(h) }, ..Style::DEFAULT }).unwrap()
    };
    let i1 = leaf(30.0, auto(), Line { start: line(1), end: auto() });
    let i2 = leaf(15.0, auto(), Line { start: line(1), end: span(2) });
    let i3 = leaf(30.0, auto(), Line { start: line(1), end: auto() });
    let i4 = leaf(15.0, auto(), Line { start: line(1), end: span(2) });
    let i5 = leaf(15.0, auto(), Line { start: auto(), end: span(2) });
    let i6 = leaf(15.0, auto(), Line { start: auto(), end: span(2) });
    let i7 = leaf(90.0, auto(), Line { start: line(3), end: auto() });
    let i8 = leaf(10.0, auto(), Line { start: line(2), end: span(2) });
    let i9 = leaf(15.0, length(50.0), Line { start: auto(), end: span(2) });
    let i10 = leaf(30.0, length(100.0), Line::AUTO);
    let i11 = leaf(10.0, auto(), Line::AUTO);
    let i12 = leaf(15.0, auto(), Line::AUTO);
    let root = tree
        .new_with_children(
            Style {
                display: Display::GridLanes,
                grid_auto_flow: GridAutoFlow::RowDense,
                size: Size { width: length(150.0), height: auto() },
                grid_template_columns: vec![length(50.0), length(50.0), length(50.0)],
                fit_tolerance: length(0.0),
                ..Style::DEFAULT
            },
            &[i1, i2, i3, i4, i5, i6, i7, i8, i9, i10, i11, i12],
        )
        .unwrap();
    tree.compute_layout(root, Size::MAX_CONTENT).unwrap();
    assert_eq!(tree.layout(i5).unwrap().location, Point { x: 50.0, y: 0.0 });
    assert_eq!(tree.layout(i6).unwrap().location, Point { x: 50.0, y: 15.0 });
    assert_eq!(tree.layout(i7).unwrap().location, Point { x: 100.0, y: 30.0 });
    assert_eq!(tree.layout(i8).unwrap().location, Point { x: 50.0, y: 120.0 });
    assert_eq!(tree.layout(i9).unwrap().location, Point { x: 0.0, y: 90.0 });
    assert_eq!(tree.layout(i10).unwrap().location, Point { x: 50.0, y: 45.0 });
    assert_eq!(tree.layout(i11).unwrap().location, Point { x: 0.0, y: 105.0 });
    assert_eq!(tree.layout(i12).unwrap().location, Point { x: 50.0, y: 105.0 });
}

/// Explicit `align-self: normal` / `justify-self: normal` on a child in the stacking axis must
/// behave as `start` rather than `stretch`, even when the container sets `stretch`.
#[test]
fn explicit_normal_self_alignment_does_not_stretch_in_stacking_axis() {
    // Column direction (vertical stacking axis): align-items: stretch, child align-self: normal.
    let mut tree: TaffyTree<f32> = TaffyTree::new();
    let child = tree
        .new_leaf_with_context(
            Style {
                align_self: Some(AlignSelf::NORMAL),
                size: Size { width: auto(), height: auto() },
                ..Style::DEFAULT
            },
            20.0,
        )
        .unwrap();
    let root = tree
        .new_with_children(
            Style {
                display: Display::GridLanes,
                size: Size { width: length(100.0), height: length(200.0) },
                grid_template_columns: vec![length(100.0)],
                align_items: AlignItems::STRETCH,
                fit_tolerance: length(0.0),
                ..Style::DEFAULT
            },
            &[child],
        )
        .unwrap();
    tree.compute_layout_with_measure(root, Size::MAX_CONTENT, |inputs, _node_id, node_context, _style| {
        let intrinsic = node_context.copied().unwrap_or(0.0);
        taffy::LayoutOutput::from_outer_size(Size {
            width: inputs.known_dimensions.width.unwrap_or(intrinsic),
            height: inputs.known_dimensions.height.unwrap_or(intrinsic),
        })
    })
    .unwrap();
    assert_eq!(tree.layout(child).unwrap().size, Size { width: 100.0, height: 20.0 });

    // Row direction (horizontal stacking axis): justify-items: stretch, child justify-self: normal.
    let mut tree: TaffyTree<f32> = TaffyTree::new();
    let child = tree
        .new_leaf_with_context(
            Style {
                justify_self: Some(AlignSelf::NORMAL),
                size: Size { width: auto(), height: auto() },
                ..Style::DEFAULT
            },
            20.0,
        )
        .unwrap();
    let root = tree
        .new_with_children(
            Style {
                display: Display::GridLanes,
                grid_lanes_direction: GridLanesDirection::Row,
                size: Size { width: length(200.0), height: length(100.0) },
                grid_template_rows: vec![length(100.0)],
                justify_items: AlignItems::STRETCH,
                fit_tolerance: length(0.0),
                ..Style::DEFAULT
            },
            &[child],
        )
        .unwrap();
    tree.compute_layout_with_measure(root, Size::MAX_CONTENT, |inputs, _node_id, node_context, _style| {
        let intrinsic = node_context.copied().unwrap_or(0.0);
        taffy::LayoutOutput::from_outer_size(Size {
            width: inputs.known_dimensions.width.unwrap_or(intrinsic),
            height: inputs.known_dimensions.height.unwrap_or(intrinsic),
        })
    })
    .unwrap();
    assert_eq!(tree.layout(child).unwrap().size, Size { width: 20.0, height: 100.0 });
}

/// When a multi-span dense item backfills into an open-end track leaving a skipped space after an
/// earlier item, a later item backfilled into that skipped space must bound the earlier item's
/// stacking-axis alignment space so `align-items: end` does not overlap it.
#[test]
fn dense_open_end_skipped_space_preserves_item_above_alignment_space() {
    let mut tree: TaffyTree<()> = TaffyTree::new();
    // Track 1: 0..100
    let t1_tall = tree
        .new_leaf(Style {
            grid_column: Line { start: line(1), end: auto() },
            size: Size { width: auto(), height: length(100.0) },
            ..Style::DEFAULT
        })
        .unwrap();
    // Track 2: 0..40
    let t2_top = tree
        .new_leaf(Style {
            grid_column: Line { start: line(2), end: auto() },
            size: Size { width: auto(), height: length(40.0) },
            ..Style::DEFAULT
        })
        .unwrap();
    // Track 3: 0..10 (its alignment space must later be bounded by `t3_backfill` at y=10..30!)
    let t3_top = tree
        .new_leaf(Style {
            grid_column: Line { start: line(3), end: auto() },
            size: Size { width: auto(), height: length(10.0) },
            ..Style::DEFAULT
        })
        .unwrap();
    // Spans 1..=2 at y=100..120, leaving skipped space 40..100 in track 2.
    let span12 = tree
        .new_leaf(Style {
            grid_column: Line { start: line(1), end: span(2) },
            size: Size { width: auto(), height: length(20.0) },
            ..Style::DEFAULT
        })
        .unwrap();
    // Auto span 2: backfills track 2 (skipped 40..100) + track 3 (open end 10..inf) at y=40..70.
    // Leaves skipped space 10..40 in track 3 directly below `t3_top`.
    let backfill23 = tree
        .new_leaf(Style {
            grid_column: Line { start: auto(), end: span(2) },
            size: Size { width: auto(), height: length(30.0) },
            ..Style::DEFAULT
        })
        .unwrap();
    // Auto span 1: backfills track 3's skipped space 10..40 at y=10..30.
    // `t3_top` must stay at y=0..10 rather than aligning to y=30 over `t3_backfill`.
    let t3_backfill =
        tree.new_leaf(Style { size: Size { width: auto(), height: length(20.0) }, ..Style::DEFAULT }).unwrap();
    let root = tree
        .new_with_children(
            Style {
                display: Display::GridLanes,
                grid_auto_flow: GridAutoFlow::RowDense,
                align_items: AlignItems::END,
                size: Size { width: length(150.0), height: length(120.0) },
                grid_template_columns: vec![length(50.0), length(50.0), length(50.0)],
                fit_tolerance: length(0.0),
                ..Style::DEFAULT
            },
            &[t1_tall, t2_top, t3_top, span12, backfill23, t3_backfill],
        )
        .unwrap();
    tree.compute_layout(root, Size::MAX_CONTENT).unwrap();
    // `backfill23` (h=30) placed at y=40..70 has 30px alignment space up to `span12` (y=100), so
    // `align-items: end` aligns it to y=70..100.
    assert_eq!(tree.layout(backfill23).unwrap().location, Point { x: 50.0, y: 70.0 });
    // `t3_top` (h=10) had its alignment space closed by `t3_backfill` at y=10, so it stays at y=0.
    assert_eq!(tree.layout(t3_top).unwrap().location, Point { x: 100.0, y: 0.0 });
    // `t3_backfill` (h=20) placed at y=10..30 aligns to the end of 10..40 -> y=20..40.
    assert_eq!(tree.layout(t3_backfill).unwrap().location, Point { x: 100.0, y: 20.0 });
}

/// Stacking-axis placements on abspos children (including lines >= 2, identical lines, named
/// areas, and static-position items) must resolve to the full padding box rather than collapsing
/// against a synthetic 1-track stacking axis.
#[test]
fn abspos_stacking_axis_lines_resolve_to_full_padding_box() {
    let mut tree: TaffyTree<()> = TaffyTree::new();
    let in_flow =
        tree.new_leaf(Style { size: Size { width: auto(), height: length(30.0) }, ..Style::DEFAULT }).unwrap();
    let abs_inset = Rect { left: length(0.0), right: length(0.0), top: length(0.0), bottom: length(0.0) };
    let r23 = tree
        .new_leaf(Style {
            position: Position::Absolute,
            inset: abs_inset,
            grid_row: Line { start: line(2), end: line(3) },
            grid_column: Line { start: line(1), end: line(2) },
            ..Style::DEFAULT
        })
        .unwrap();
    let r2 = tree
        .new_leaf(Style {
            position: Position::Absolute,
            inset: abs_inset,
            grid_row: Line { start: line(2), end: auto() },
            grid_column: Line { start: line(2), end: line(3) },
            ..Style::DEFAULT
        })
        .unwrap();
    let r11 = tree
        .new_leaf(Style {
            position: Position::Absolute,
            inset: abs_inset,
            grid_row: Line { start: line(1), end: line(1) },
            grid_column: Line { start: line(1), end: line(2) },
            ..Style::DEFAULT
        })
        .unwrap();
    let area_b = tree
        .new_leaf(Style {
            position: Position::Absolute,
            inset: abs_inset,
            grid_row: Line {
                start: GridPlacement::NamedLine("b".into(), 0),
                end: GridPlacement::NamedLine("b".into(), 0),
            },
            grid_column: Line {
                start: GridPlacement::NamedLine("b".into(), 0),
                end: GridPlacement::NamedLine("b".into(), 0),
            },
            ..Style::DEFAULT
        })
        .unwrap();
    let static_r2 = tree
        .new_leaf(Style {
            position: Position::Absolute,
            grid_row: Line { start: line(2), end: auto() },
            grid_column: Line { start: line(2), end: line(3) },
            size: Size { width: length(20.0), height: length(20.0) },
            ..Style::DEFAULT
        })
        .unwrap();
    let root = tree
        .new_with_children(
            Style {
                display: Display::GridLanes,
                position: Position::Relative,
                size: Size { width: length(110.0), height: length(200.0) },
                padding: Rect { left: length(10.0), right: length(10.0), top: length(10.0), bottom: length(10.0) },
                border: Rect { left: length(5.0), right: length(5.0), top: length(5.0), bottom: length(5.0) },
                grid_template_columns: vec![length(40.0), length(40.0)],
                grid_template_areas: Some(GridTemplateAreas {
                    areas: vec![
                        GridTemplateArea { name: "a".into(), row_start: 1, row_end: 2, column_start: 1, column_end: 2 },
                        GridTemplateArea { name: "b".into(), row_start: 1, row_end: 2, column_start: 2, column_end: 3 },
                        GridTemplateArea { name: "c".into(), row_start: 2, row_end: 3, column_start: 1, column_end: 2 },
                        GridTemplateArea { name: "d".into(), row_start: 2, row_end: 3, column_start: 2, column_end: 3 },
                    ],
                    row_count: 2,
                    column_count: 2,
                }),
                ..Style::DEFAULT
            },
            &[in_flow, r23, r2, r11, area_b, static_r2],
        )
        .unwrap();
    tree.compute_layout(root, Size::MAX_CONTENT).unwrap();
    assert_eq!(tree.layout(r23).unwrap().location, Point { x: 15.0, y: 5.0 });
    assert_eq!(tree.layout(r23).unwrap().size, Size { width: 40.0, height: 190.0 });
    assert_eq!(tree.layout(r2).unwrap().location, Point { x: 55.0, y: 5.0 });
    assert_eq!(tree.layout(r2).unwrap().size, Size { width: 40.0, height: 190.0 });
    assert_eq!(tree.layout(r11).unwrap().location, Point { x: 15.0, y: 5.0 });
    assert_eq!(tree.layout(r11).unwrap().size, Size { width: 40.0, height: 190.0 });
    assert_eq!(tree.layout(area_b).unwrap().location, Point { x: 55.0, y: 5.0 });
    assert_eq!(tree.layout(area_b).unwrap().size, Size { width: 40.0, height: 190.0 });
    assert_eq!(tree.layout(static_r2).unwrap().location, Point { x: 55.0, y: 5.0 });
    assert_eq!(tree.layout(static_r2).unwrap().size, Size { width: 20.0, height: 20.0 });
}

/// `DetailedLayoutInfo::GridLanes` must expose tracks only in the grid axis (`"none"` in
/// `getComputedStyle` for the stacking axis) in both column and row directions.
#[test]
fn detailed_grid_lanes_info_exposes_only_grid_axis_tracks() {
    let mut tree: TaffyTree<()> = TaffyTree::new();
    let item =
        tree.new_leaf(Style { size: Size { width: length(20.0), height: length(30.0) }, ..Style::DEFAULT }).unwrap();
    let col_root = tree
        .new_with_children(
            Style {
                display: Display::GridLanes,
                size: Size { width: length(100.0), height: length(200.0) },
                grid_template_columns: vec![length(40.0), length(40.0)],
                ..Style::DEFAULT
            },
            &[item],
        )
        .unwrap();
    tree.compute_layout(col_root, Size::MAX_CONTENT).unwrap();
    match tree.detailed_layout_info(col_root) {
        DetailedLayoutInfo::GridLanes(info) => {
            assert_eq!(info.grid_axis, AbsoluteAxis::Horizontal);
            assert!(info.rows().is_none());
            assert!(info.columns().is_some());
            assert_eq!(info.grid_template_columns(1.0), "40px 40px");
            assert_eq!(info.grid_template_rows(1.0), "none");
        }
        other => panic!("expected DetailedLayoutInfo::GridLanes, got {other:?}"),
    }

    let row_item =
        tree.new_leaf(Style { size: Size { width: length(30.0), height: length(20.0) }, ..Style::DEFAULT }).unwrap();
    let row_root = tree
        .new_with_children(
            Style {
                display: Display::GridLanes,
                grid_lanes_direction: GridLanesDirection::Row,
                size: Size { width: length(200.0), height: length(100.0) },
                grid_template_rows: vec![length(40.0), length(40.0)],
                ..Style::DEFAULT
            },
            &[row_item],
        )
        .unwrap();
    tree.compute_layout(row_root, Size::MAX_CONTENT).unwrap();
    match tree.detailed_layout_info(row_root) {
        DetailedLayoutInfo::GridLanes(info) => {
            assert_eq!(info.grid_axis, AbsoluteAxis::Vertical);
            assert!(info.rows().is_some());
            assert!(info.columns().is_none());
            assert_eq!(info.grid_template_rows(1.0), "40px 40px");
            assert_eq!(info.grid_template_columns(1.0), "none");
        }
        other => panic!("expected DetailedLayoutInfo::GridLanes, got {other:?}"),
    }
}

/// `DetailedGridLanesInfo::items` must be recorded in document order, not definite-first internal order.
#[test]
fn detailed_grid_lanes_info_items_preserve_document_order() {
    let mut tree: TaffyTree<()> = TaffyTree::new();
    // Auto item appears first in document order and lands in column 1 (lines 1..2).
    let auto_item =
        tree.new_leaf(Style { size: Size { width: auto(), height: length(20.0) }, ..Style::DEFAULT }).unwrap();
    // Definite item appears second in document order and is pinned to column 2 (lines 2..3).
    let definite_item = tree
        .new_leaf(Style {
            grid_column: Line { start: line(2), end: line(3) },
            size: Size { width: auto(), height: length(20.0) },
            ..Style::DEFAULT
        })
        .unwrap();
    let root = tree
        .new_with_children(
            Style {
                display: Display::GridLanes,
                size: Size { width: length(100.0), height: auto() },
                grid_template_columns: vec![length(50.0), length(50.0)],
                ..Style::DEFAULT
            },
            &[auto_item, definite_item],
        )
        .unwrap();
    tree.compute_layout(root, Size::MAX_CONTENT).unwrap();
    match tree.detailed_layout_info(root) {
        DetailedLayoutInfo::GridLanes(info) => {
            assert_eq!(info.items.len(), 2);
            assert_eq!((info.items[0].start, info.items[0].end), (1, 2));
            assert_eq!((info.items[1].start, info.items[1].end), (2, 3));
        }
        other => panic!("expected DetailedLayoutInfo::GridLanes, got {other:?}"),
    }
}
