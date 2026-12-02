#[cfg(any(feature = "std", all(feature = "alloc", feature = "hashbrown")))]
fn check_default(mut map: impl petgraph_core::graph::storable::DataContainer<u8, usize>) {
    assert_eq!(*map.get(1), 7);
    *map.get_mut(1) += 1;
    assert_eq!(*map.get(1), 8);
    assert_eq!(*map.get(2), 7);
    map.remove(1);
    assert_eq!(*map.get(1), 7);
}

#[cfg(feature = "std")]
#[test]
fn std_hash_map() {
    use petgraph_core::graph::storable::containers::DefaultHashMapStd;
    check_default(DefaultHashMapStd::with_hasher(
        7,
        std::hash::RandomState::new(),
    ));
}

#[cfg(all(feature = "alloc", feature = "hashbrown"))]
#[test]
fn hashbrown_hash_map() {
    use core::hash::BuildHasherDefault;
    use petgraph_core::graph::storable::containers::DefaultHashMapHashbrown;
    use std::hash::DefaultHasher;
    check_default(DefaultHashMapHashbrown::with_hasher(
        7,
        BuildHasherDefault::<DefaultHasher>::new(),
    ));
}
