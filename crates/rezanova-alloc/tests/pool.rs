// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The pool against a model, over a source of memory that watches every request and can refuse any of them. Run under
//! Miri too (the sets are smaller there): `docs/architecture/engine/core-alloc1-spec.md` §5.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;

use rezanova_alloc::Pool;

/// The system allocator, watched: it knows every block it gave out, hands out dirty memory, and refuses request
/// number `refuse`. Whatever the pool keeps is returned when the source goes away.
#[derive(Default)]
struct Source {
    given: RefCell<BTreeMap<usize, (*mut u8, Layout)>>,
    requests: Cell<usize>,
    refuse: Cell<Option<usize>>,
}

impl Source {
    fn refuses(&self) -> bool {
        let n = self.requests.get();
        self.requests.set(n + 1);
        self.refuse.get() == Some(n)
    }

    fn give(&self, ptr: *mut u8, layout: Layout) -> *mut u8 {
        assert!(!ptr.is_null());
        self.given.borrow_mut().insert(ptr as usize, (ptr, layout));
        ptr
    }

    /// Whether `ptr` starts a block this source gave out for exactly `layout`.
    fn gave(&self, ptr: *mut u8, layout: Layout) -> bool {
        self.given.borrow().get(&(ptr as usize)).is_some_and(|g| g.1 == layout)
    }

    fn bytes(&self) -> usize {
        self.given.borrow().values().map(|g| g.1.size()).sum()
    }
}

impl Drop for Source {
    fn drop(&mut self) {
        for (ptr, layout) in self.given.borrow().values() {
            // SAFETY: given out for this layout and not returned.
            unsafe { System.dealloc(*ptr, *layout) }
        }
    }
}

struct Handle<'a>(&'a Source);

// SAFETY: forwards to the system allocator, or returns null.
unsafe impl GlobalAlloc for Handle<'_> {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if self.0.refuses() {
            return std::ptr::null_mut();
        }
        let ptr = unsafe { System.alloc(layout) };
        unsafe { ptr.write_bytes(0xA5, layout.size()) };
        self.0.give(ptr, layout)
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        if self.0.refuses() {
            return std::ptr::null_mut();
        }
        self.0.give(unsafe { System.alloc_zeroed(layout) }, layout)
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        let given = self.0.given.borrow_mut().remove(&(ptr as usize));
        assert_eq!(
            given.map(|g| g.1),
            Some(layout),
            "returned to the source as it was given"
        );
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        if self.0.refuses() {
            return std::ptr::null_mut();
        }
        let given = self.0.given.borrow_mut().remove(&(ptr as usize));
        assert_eq!(given.map(|g| g.1), Some(layout), "grown by the source as it was given");
        let new = Layout::from_size_align(new_size, layout.align()).unwrap();
        self.0.give(unsafe { System.realloc(ptr, layout, new_size) }, new)
    }
}

/// SplitMix64.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }

    /// Mostly small sizes, as the engines ask for; sometimes around the limit or far over it.
    fn size(&mut self) -> usize {
        match self.below(16) {
            0..=9 => 1 + self.below(64),
            10..=12 => 1 + self.below(256),
            13..=14 => 1 + self.below(700),
            _ => 1 + self.below(if cfg!(miri) { 1_200 } else { 9_000 }),
        }
    }

    fn align(&mut self) -> usize {
        match self.below(12) {
            0 => 16 << self.below(3),
            n => 1 << (n % 4),
        }
    }
}

struct Block {
    ptr: *mut u8,
    layout: Layout,
    seed: u8,
}

/// The blocks a program holds, each filled with its own pattern.
struct Model<'a> {
    pool: Pool<Handle<'a>>,
    blocks: Vec<Block>,
    ends: BTreeMap<usize, usize>,
    seed: u8,
}

impl<'a> Model<'a> {
    fn new(source: &'a Source) -> Self {
        Model {
            pool: Pool::new(Handle(source)),
            blocks: Vec::new(),
            ends: BTreeMap::new(),
            seed: 0,
        }
    }

    /// Takes in a new block: aligned, and apart from every other block. Then fills it.
    fn hold(&mut self, ptr: *mut u8, layout: Layout) {
        let (start, end) = (ptr as usize, ptr as usize + layout.size());
        assert_eq!(start % layout.align(), 0, "{layout:?} is aligned");
        if let Some((s, e)) = self.ends.range(..end).next_back() {
            assert!(
                *e <= start,
                "{layout:?} at {start:#x} overlaps the block {s:#x}..{e:#x}"
            );
        }
        self.ends.insert(start, end);
        self.seed = self.seed.wrapping_add(37);
        for i in 0..layout.size() {
            // SAFETY: inside the block.
            unsafe { ptr.add(i).write(self.seed ^ i as u8) }
        }
        self.blocks.push(Block {
            ptr,
            layout,
            seed: self.seed,
        });
    }

    /// The first `n` bytes at `ptr` are the ones written for `seed`.
    fn check(ptr: *mut u8, n: usize, seed: u8) {
        for i in 0..n {
            // SAFETY: inside the block.
            assert_eq!(unsafe { ptr.add(i).read() }, seed ^ i as u8, "byte {i} of {n} is kept");
        }
    }

    fn release(&mut self, i: usize) -> Block {
        let b = self.blocks.swap_remove(i);
        Self::check(b.ptr, b.layout.size(), b.seed);
        self.ends.remove(&(b.ptr as usize));
        b
    }

    fn alloc(&mut self, layout: Layout, zeroed: bool) -> bool {
        // SAFETY: the size is not zero.
        let ptr = unsafe {
            if zeroed {
                self.pool.alloc_zeroed(layout)
            } else {
                self.pool.alloc(layout)
            }
        };
        if ptr.is_null() {
            return false;
        }
        if zeroed {
            for i in 0..layout.size() {
                assert_eq!(unsafe { ptr.add(i).read() }, 0, "byte {i} of a zeroed {layout:?}");
            }
        }
        self.hold(ptr, layout);
        true
    }

    fn dealloc(&mut self, i: usize) {
        let b = self.release(i);
        // SAFETY: held for this layout.
        unsafe { self.pool.dealloc(b.ptr, b.layout) }
    }

    fn realloc(&mut self, i: usize, size: usize) -> bool {
        let old = self.release(i);
        let ptr = unsafe { self.pool.realloc(old.ptr, old.layout, size) };
        if ptr.is_null() {
            Self::check(old.ptr, old.layout.size(), old.seed);
            self.hold(old.ptr, old.layout);
            return false;
        }
        Self::check(ptr, old.layout.size().min(size), old.seed);
        self.hold(ptr, Layout::from_size_align(size, old.layout.align()).unwrap());
        true
    }

    /// One random operation; false when memory was refused.
    fn step(&mut self, r: &mut Random, most: usize) -> bool {
        let n = self.blocks.len();
        match r.below(10) {
            0..=4 if n < most => {
                let layout = Layout::from_size_align(r.size(), r.align()).unwrap();
                self.alloc(layout, r.below(3) == 0)
            }
            5..=6 if n > 0 => self.realloc(r.below(n), r.size()),
            _ if n > 0 => {
                self.dealloc(r.below(n));
                true
            }
            _ => true,
        }
    }

    fn clear(&mut self) {
        while !self.blocks.is_empty() {
            self.dealloc(self.blocks.len() - 1);
        }
    }
}

const STEPS: usize = if cfg!(miri) { 400 } else { 60_000 };

/// The block a test asked for and goes on to use: these sources refuse nothing, so there must be one.
fn given(ptr: *mut u8) -> *mut u8 {
    if !ptr.is_null() {
        return ptr;
    }
    panic!("memory was refused");
}

fn layout(size: usize, align: usize) -> Layout {
    Layout::from_size_align(size, align).unwrap()
}

#[test]
fn random_programs_keep_every_block_whole() {
    for (seed, most) in [(1, 12), (2, 300), (3, 3_000)] {
        let source = Source::default();
        let (mut m, mut r) = (Model::new(&source), Random(seed));
        for _ in 0..STEPS {
            assert!(m.step(&mut r, most));
        }
        m.clear();
    }
}

#[test]
fn every_size_and_alignment() {
    let source = Source::default();
    let mut m = Model::new(&source);
    let step = if cfg!(miri) { 157 } else { 1 };
    for align in [1, 2, 4, 8, 16, 32, 64] {
        for size in (1..=1_100)
            .step_by(step)
            .chain([7, 8, 9, 63, 64, 65, 255, 256, 257, 511, 512, 513])
        {
            assert!(m.alloc(layout(size, align), size % 2 == 0));
            if m.blocks.len() > 40 {
                m.dealloc(size % 40);
            }
        }
    }
    m.clear();
}

#[test]
fn growing_and_shrinking_across_every_limit() {
    let source = Source::default();
    let mut m = Model::new(&source);
    let sizes = if cfg!(miri) {
        vec![1, 9, 64, 65, 512, 513]
    } else {
        vec![
            1, 7, 8, 9, 16, 17, 24, 64, 65, 128, 129, 256, 257, 512, 513, 1_024, 5_000,
        ]
    };
    for align in [1, 4, 8, 16] {
        for &from in &sizes {
            for &to in &sizes {
                assert!(m.alloc(layout(from, align), false));
                assert!(m.realloc(0, to));
                m.dealloc(0);
            }
        }
    }
}

/// Memory is refused at every request in turn: null comes back, every block stays whole, and the program goes on.
#[test]
fn a_refused_request_changes_nothing() {
    let steps = if cfg!(miri) { 120 } else { 1_000 };
    let run = |refuse: Option<usize>| {
        let source = Source::default();
        source.refuse.set(refuse);
        let (mut m, mut r) = (Model::new(&source), Random(9));
        let refused = (0..steps).filter(|_| !m.step(&mut r, 60)).count();
        m.clear();
        (source.requests.get(), refused)
    };
    let (requests, refused) = run(None);
    assert_eq!(refused, 0);
    assert!(requests > 5);
    for k in 0..requests {
        assert_eq!(
            run(Some(k)).1,
            1,
            "request {k} is refused once, and the program is told"
        );
    }
}

#[test]
fn a_freed_block_is_used_again_and_the_source_is_left_alone() {
    let source = Source::default();
    let pool = Pool::new(Handle(&source));
    let (a, b) = (layout(20, 4), layout(24, 8));
    unsafe {
        let first = given(pool.alloc(a));
        pool.dealloc(first, a);
        for _ in 0..1_000 {
            let again = given(pool.alloc(b));
            assert_eq!(again, first, "20 and 24 bytes share a size");
            pool.dealloc(again, b);
        }
        let kept = given(pool.alloc(a));
        assert_eq!(given(pool.realloc(kept, a, 23)), kept, "still the same size of block");
    }
    assert_eq!(source.requests.get(), 1);
}

/// No freed block is forgotten: the same number of blocks comes back, each once, without asking for more memory.
#[test]
fn every_freed_block_comes_back() {
    let source = Source::default();
    let pool = Pool::new(Handle(&source));
    let l = layout(40, 8);
    let take = || {
        let mut all: Vec<_> = (0..500).map(|_| unsafe { given(pool.alloc(l)) }).collect();
        all.sort_unstable();
        all
    };
    let first = take();
    let requests = source.requests.get();
    for ptr in &first {
        unsafe { pool.dealloc(*ptr, l) }
    }
    assert_eq!(take(), first);
    assert_eq!(source.requests.get(), requests);
}

#[test]
fn large_and_strictly_aligned_blocks_go_to_the_source_unchanged() {
    let source = Source::default();
    let pool = Pool::new(Handle(&source));
    unsafe {
        for l in [layout(513, 1), layout(70_000, 8), layout(8, 16), layout(512, 32)] {
            let ptr = given(pool.alloc(l));
            assert!(source.gave(ptr, l), "{l:?}");
            pool.dealloc(ptr, l);
            assert!(!source.gave(ptr, l));
            let ptr = given(pool.alloc_zeroed(l));
            assert!(source.gave(ptr, l));
            let ptr = given(pool.realloc(ptr, l, 2_000));
            assert!(source.gave(ptr, layout(2_000, l.align())));
        }
        let small = given(pool.alloc(layout(512, 8)));
        assert!(!source.gave(small, layout(512, 8)), "cut from a chunk");
    }
}

/// Chunks start small and grow, the end of a chunk is used, and nothing is set aside beyond the sizes' rounding.
#[test]
fn chunks_grow_and_their_ends_are_used() {
    let source = Source::default();
    let pool = Pool::new(Handle(&source));
    let chunks = |n: usize| {
        let given = source.given.borrow();
        let mut sizes: Vec<_> = given.values().map(|g| g.1.size()).collect();
        sizes.sort_unstable();
        assert_eq!(sizes.len(), n, "{sizes:?}");
        sizes
    };
    unsafe {
        let first = given(pool.alloc(layout(512, 8))) as usize;
        for _ in 0..30 {
            given(pool.alloc(layout(512, 8)));
        }
        assert_eq!(chunks(1), [16_256]);
        given(pool.alloc(layout(512, 8)));
        assert_eq!(chunks(2), [16_256, 32_640]);
        let end = given(pool.alloc(layout(384, 8))) as usize;
        assert_eq!(end - first, 31 * 512, "the first chunk's last 384 bytes");
        for _ in 0..1_000 {
            given(pool.alloc(layout(512, 8)));
        }
    }
    assert_eq!(source.given.borrow().values().map(|g| g.1.size()).max(), Some(65_408));
    // Each chunk but the current one ends in less than one block, which only smaller sizes can use.
    let ends = 512 * source.given.borrow().len();
    assert!(source.bytes() < 1_032 * 512 + 384 + ends + 65_408);
}
