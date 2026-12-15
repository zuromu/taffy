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
