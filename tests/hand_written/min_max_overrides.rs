#[cfg(test)]
mod min_max_overrides {
    use taffy::prelude::*;
    use taffy_test_helpers::new_test_tree;

    #[test]
    fn min_overrides_max() {
        let mut taffy = new_test_tree();

        let child = taffy
            .new_leaf(Style {
                size: Size { width: Dimension::from_length(50.0), height: Dimension::from_length(50.0) },
                min_size: Size {
                    width: LengthPercentageAuto::from_length(100.0),
                    height: LengthPercentageAuto::from_length(100.0),
                },
                max_size: Size {
                    width: LengthPercentageAuto::from_length(10.0),
                    height: LengthPercentageAuto::from_length(10.0),
                },
                ..Default::default()
            })
            .unwrap();

        taffy
            .compute_layout(
                child,
                Size { width: AvailableSpace::Definite(100.0), height: AvailableSpace::Definite(100.0) },
            )
            .unwrap();

        assert_eq!(taffy.layout(child).unwrap().size, Size { width: 100.0, height: 100.0 });
    }

    #[test]
    fn max_overrides_size() {
        let mut taffy = new_test_tree();

        let child = taffy
            .new_leaf(Style {
                size: Size { width: Dimension::from_length(50.0), height: Dimension::from_length(50.0) },
                max_size: Size {
                    width: LengthPercentageAuto::from_length(10.0),
                    height: LengthPercentageAuto::from_length(10.0),
                },
                ..Default::default()
            })
            .unwrap();

        taffy
            .compute_layout(
                child,
                Size { width: AvailableSpace::Definite(100.0), height: AvailableSpace::Definite(100.0) },
            )
            .unwrap();

        assert_eq!(taffy.layout(child).unwrap().size, Size { width: 10.0, height: 10.0 });
    }

    #[test]
    fn min_overrides_size() {
        let mut taffy = new_test_tree();

        let child = taffy
            .new_leaf(Style {
                size: Size { width: Dimension::from_length(50.0), height: Dimension::from_length(50.0) },
                min_size: Size {
                    width: LengthPercentageAuto::from_length(100.0),
                    height: LengthPercentageAuto::from_length(100.0),
                },
                ..Default::default()
            })
            .unwrap();

        taffy
            .compute_layout(
                child,
                Size { width: AvailableSpace::Definite(100.0), height: AvailableSpace::Definite(100.0) },
            )
            .unwrap();

        assert_eq!(taffy.layout(child).unwrap().size, Size { width: 100.0, height: 100.0 });
    }

    /// A flex container with an auto main size must size itself from its items' main sizes
    /// clamped by their max (and min) sizes, not from their unclamped flex base sizes.
    /// https://github.com/DioxusLabs/taffy/issues/1424
    #[test]
    fn flex_container_auto_main_size_respects_item_max_size() {
        let mut taffy = new_test_tree();

        let item = taffy
            .new_leaf(Style {
                size: Size { width: Dimension::from_length(400.0), height: Dimension::from_length(500.0) },
                max_size: Size { width: LengthPercentageAuto::AUTO, height: LengthPercentageAuto::from_length(75.0) },
                ..Default::default()
            })
            .unwrap();

        let column = taffy
            .new_with_children(
                Style {
                    display: Display::Flex,
                    flex_direction: FlexDirection::Column,
                    size: Size { width: Dimension::from_length(400.0), height: auto() },
                    ..Default::default()
                },
                &[item],
            )
            .unwrap();

        taffy
            .compute_layout(
                column,
                Size { width: AvailableSpace::Definite(1000.0), height: AvailableSpace::Definite(600.0) },
            )
            .unwrap();

        assert_eq!(taffy.layout(column).unwrap().size.height, 75.0);
        assert_eq!(taffy.layout(item).unwrap().size.height, 75.0);
    }
}
