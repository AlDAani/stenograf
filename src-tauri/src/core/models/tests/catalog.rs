use std::collections::HashSet;

use super::super::{catalog, find};

#[test]
fn catalog_ids_are_unique() {
    let ids: HashSet<_> = catalog().into_iter().map(|m| m.id).collect();
    assert_eq!(ids.len(), catalog().len());
}

#[test]
fn find_returns_the_recommended_model() {
    let info = find("gigaam-v4").expect("gigaam-v4");
    assert!(info.recommended);
    assert!(find("missing").is_none());
}
