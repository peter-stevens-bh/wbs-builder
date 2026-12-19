#[derive(Debug, PartialEq, Eq)]
// The selector is intentionally not wired until the later help UI gates.
#[allow(dead_code)]
pub(crate) enum Placement {
    Right,
    Left,
    Below,
}

// Keep this production policy available until a dialog can use it.
#[allow(dead_code)]
pub(crate) fn select_placement(right: bool, left: bool, below: bool) -> Option<Placement> {
    if right {
        Some(Placement::Right)
    } else if left {
        Some(Placement::Left)
    } else if below {
        Some(Placement::Below)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_first_safe_placement_in_approved_order() {
        for (candidates, expected) in [
            ((true, true, true), Some(Placement::Right)),
            ((false, true, true), Some(Placement::Left)),
            ((false, false, true), Some(Placement::Below)),
            ((false, false, false), None),
        ] {
            let (right, left, below) = candidates;
            assert_eq!(
                select_placement(right, left, below),
                expected,
                "{candidates:?}"
            );
        }
    }
}
