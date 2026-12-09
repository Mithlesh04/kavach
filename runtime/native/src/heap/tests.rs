// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

/// Reading the data of an object with only slots takes no memory:
/// each thread used to leak a box for it, lost when the thread ended.
#[test]
fn the_data_of_slots_takes_no_memory() {
    crate::send::tests::set_shapes();
    std::thread::spawn(|| {
        // The test types' `Pair`, a record of two words.
        let p = super::alloc_fixed(kavach_kir::Type::Ref(6), 0, 2);
        let (_, held) = crate::rt_memory::watch::watch(|| {
            assert!(matches!(*super::data(p).borrow(), super::Data::Slots));
        });
        super::release(p);
        assert_eq!(held, 0, "a block taken and kept");
    })
    .join()
    .expect("the thread ends");
}
