use std::collections::HashMap;

use super::sign;

#[test]
fn each_sign_is_as_frequent_as_the_others() {
    let mut seen = HashMap::new();
    for sign in (0..=255).filter_map(sign) {
        *seen.entry(sign).or_insert(0) += 1;
    }
    assert_eq!(seen.len(), 31);
    assert!(seen.values().all(|times| *times == 8), "{seen:?}");
}
