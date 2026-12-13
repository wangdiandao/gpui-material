/// Logical main-axis arrangement for items inside a horizontal container such as
/// `ButtonGroup` or docked `Toolbar`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ContentArrangement {
    /// Packs items toward the leading edge (respects RTL).
    #[default]
    Start,
    /// Centers items within the available horizontal space.
    Center,
    /// Packs items toward the trailing edge (respects RTL).
    End,
    /// Distributes remaining space evenly between items.
    SpaceBetween,
    /// Distributes remaining space around each item, with half-size outer margins.
    SpaceAround,
    /// Distributes remaining space equally between items and both outer edges.
    SpaceEvenly,
}

#[cfg(test)]
mod tests {
    use super::ContentArrangement;

    #[test]
    fn default_is_start_and_all_variants_are_distinct() {
        assert_eq!(ContentArrangement::default(), ContentArrangement::Start);

        let all = [
            ContentArrangement::Start,
            ContentArrangement::Center,
            ContentArrangement::End,
            ContentArrangement::SpaceBetween,
            ContentArrangement::SpaceAround,
            ContentArrangement::SpaceEvenly,
        ];
        for (i, a) in all.iter().enumerate() {
            let copied: ContentArrangement = *a;
            assert_eq!(copied, *a);
            assert!(!format!("{a:?}").is_empty());
            for (j, b) in all.iter().enumerate() {
                assert_eq!(i == j, a == b);
            }
        }
    }
}
