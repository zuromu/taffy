use taffy::prelude::*;
use taffy::{Direction, Overflow, Point};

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
