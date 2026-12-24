// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! `rezanova-alloc`: a fast allocator for small blocks, for the WebAssembly engine modules (CORE-ALLOC1;
//! `docs/architecture/engine/core-alloc1-spec.md`). It holds no math.
//!
//! The engines ask for up to 60 million blocks in one problem, and 97% of them are 128 bytes or smaller. [`Pool`]
//! serves blocks of up to 512 bytes itself and leaves everything else to the allocator it is built on:
//! - a size is rounded up to one of 20 ([`SIZES`]), and each has a list of freed blocks, the last one freed first;
//! - with an empty list, the block is cut from the current chunk; chunks come from the source and grow from 16 KiB to
//!   64 KiB, and the end of a chunk goes on the lists;
//! - a chunk is never returned, and a freed block serves its own size only. An engine instance runs one problem and
//!   is discarded, so nothing builds up between problems.
//!
//! One thread only: as a global allocator it exists for wasm32 without atomics. Native builds keep the system's.
#![no_std]
#![warn(missing_docs)]

use core::alloc::{GlobalAlloc, Layout};
use core::cell::UnsafeCell;
use core::ptr::null_mut;

#[cfg(all(target_family = "wasm", target_feature = "atomics"))]
compile_error!("rezanova-alloc has no lock: it must not be built for WebAssembly with threads");

/// The largest block the pool serves itself.
const LIMIT: usize = 512;
/// The strictest alignment it serves: every size and every chunk is a multiple of it.
const ALIGN: usize = 8;
/// Entries in the tables by size class: the classes are 1 to 20, and a power of two lets a mask replace a bounds check.
const CLASSES: usize = 32;

/// The block sizes, by class. Class 0 stands for "not from the pool".
const SIZES: [usize; CLASSES] = {
    let small = [
        0, 8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320, 384, 448, LIMIT,
    ];
    let mut sizes = [0; CLASSES];
    let mut c = 0;
    while c < small.len() {
        // A freed block holds a pointer, and blocks of every size lie side by side in a chunk.
        assert!(small[c].is_multiple_of(ALIGN) && (c == 0 || small[c] > small[c - 1]));
        assert!(c == 0 || small[c] >= size_of::<*mut u8>());
        sizes[c] = small[c];
        c += 1;
    }
    assert!(align_of::<*mut u8>() <= ALIGN);
    sizes
};

/// The class of a size, by the size in eighths rounded up.
const CLASS: [u8; LIMIT / ALIGN + 1] = {
    let mut class = [0; LIMIT / ALIGN + 1];
    let (mut i, mut c) = (1, 1);
    while i < class.len() {
        while SIZES[c] < i * ALIGN {
            c += 1;
        }
        class[i] = c as u8;
        i += 1;
    }
    class
};

/// What a chunk leaves of a round size for the source's own bookkeeping, so that a 64 KiB chunk with it still fits one
/// page of WebAssembly memory.
const SPARE: usize = 128;
const FIRST_CHUNK: usize = 16 * 1024 - SPARE;
const LAST_CHUNK: usize = 64 * 1024 - SPARE;

/// The class that serves `layout`, or 0 for a block the source serves.
#[inline(always)]
fn class_of(layout: &Layout) -> usize {
    if layout.size() <= LIMIT && layout.align() <= ALIGN {
        CLASS[layout.size().div_ceil(ALIGN)] as usize
    } else {
        0
    }
}

struct State {
    /// The freed blocks of each class: the first one, which holds the address of the next.
    free: [*mut u8; CLASSES],
    /// The part of the current chunk that was never handed out.
    next: *mut u8,
    left: usize,
    /// The size of the next chunk.
    chunk: usize,
}

/// An allocator for one thread: small blocks from free lists, the rest from `source`.
///
/// It returns null only when `source` does, and then nothing has changed.
pub struct Pool<S> {
    source: S,
    state: UnsafeCell<State>,
}

// SAFETY: without atomics a WebAssembly module has one thread, so no two calls can overlap. No other target gets this:
// a static `Pool` does not compile there.
#[cfg(all(target_family = "wasm", not(target_feature = "atomics")))]
unsafe impl<S> Sync for Pool<S> {}

impl<S: GlobalAlloc> Pool<S> {
    /// An empty pool over `source`.
    pub const fn new(source: S) -> Self {
        let state = State {
            free: [null_mut(); CLASSES],
            next: null_mut(),
            left: 0,
            chunk: FIRST_CHUNK,
        };
        Pool {
            source,
            state: UnsafeCell::new(state),
        }
    }

    /// A block of class `c`, not cleared.
    ///
    /// # Safety
    /// `c` is a class from 1 to 20.
    #[inline(always)]
    unsafe fn take(&self, c: usize) -> *mut u8 {
        let state = self.state.get();
        // SAFETY: one thread, and no reference into the state is held anywhere. A listed block is free, at least a
        // pointer long and aligned for one, and holds the next block's address or null.
        unsafe {
            let block = (*state).free[c % CLASSES];
            if block.is_null() {
                return self.cut(c);
            }
            (*state).free[c % CLASSES] = block.cast::<*mut u8>().read();
            block
        }
    }

    /// Puts a block on the list of class `c`.
    ///
    /// # Safety
    /// `block` has the size of class `c`, came from this pool and is not used any more.
    #[inline(always)]
    unsafe fn put(&self, block: *mut u8, c: usize) {
        let state = self.state.get();
        // SAFETY: as in `take`; the caller gives the block up.
        unsafe {
            block.cast::<*mut u8>().write((*state).free[c % CLASSES]);
            (*state).free[c % CLASSES] = block;
        }
    }

    /// A block of class `c` cut from the current chunk, or from a new one when the rest is too short.
    ///
    /// # Safety
    /// `c` is a class from 1 to 20.
    #[cold]
    #[inline(never)]
    unsafe fn cut(&self, c: usize) -> *mut u8 {
        let (state, size) = (self.state.get(), SIZES[c % CLASSES]);
        // SAFETY: one thread, and no reference into the state is held, also not while the source runs. `next..next + left`
        // is the unused part of a chunk, and it starts and ends on a multiple of `ALIGN`.
        unsafe {
            if (*state).left < size {
                let bytes = (*state).chunk;
                let chunk = self.source.alloc(Layout::from_size_align_unchecked(bytes, ALIGN));
                if chunk.is_null() {
                    return chunk;
                }
                self.list_rest();
                (*state).next = chunk;
                (*state).left = bytes;
                if bytes < LAST_CHUNK {
                    (*state).chunk = 2 * (bytes + SPARE) - SPARE;
                }
            }
            let block = (*state).next;
            (*state).next = block.add(size);
            (*state).left -= size;
            block
        }
    }

    /// Lists the unused rest of the current chunk as blocks, the largest that fit first.
    ///
    /// # Safety
    /// `next` and `left` describe that rest, and are set anew after the call.
    unsafe fn list_rest(&self) {
        let state = self.state.get();
        // SAFETY: each block lies in the rest, which has not been handed out, and is passed over once.
        unsafe {
            while (*state).left >= ALIGN {
                let left = (*state).left.min(LIMIT);
                let mut c = CLASS[left / ALIGN] as usize;
                if SIZES[c] > left {
                    c -= 1;
                }
                self.put((*state).next, c);
                (*state).next = (*state).next.add(SIZES[c]);
                (*state).left -= SIZES[c];
            }
        }
    }
}

// SAFETY: a block from `take` is at least as long as its layout, aligned to `ALIGN`, and in no list while it is held;
// all other blocks are the source's, passed with the caller's own arguments. A block's layout alone decides which of
// the two it is, so `dealloc` and `realloc` reach the same side as `alloc`. Nothing here panics.
unsafe impl<S: GlobalAlloc> GlobalAlloc for Pool<S> {
    #[inline]
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        match class_of(&layout) {
            0 => unsafe { self.source.alloc(layout) },
            c => unsafe { self.take(c) },
        }
    }

    #[inline]
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        match class_of(&layout) {
            0 => unsafe { self.source.alloc_zeroed(layout) },
            c => unsafe {
                let block = self.take(c);
                if !block.is_null() {
                    block.write_bytes(0, layout.size());
                }
                block
            },
        }
    }

    #[inline]
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        match class_of(&layout) {
            0 => unsafe { self.source.dealloc(ptr, layout) },
            c => unsafe { self.put(ptr, c) },
        }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        // SAFETY: the caller promises a size that does not overflow when rounded up to the alignment.
        let new = unsafe { Layout::from_size_align_unchecked(new_size, layout.align()) };
        match (class_of(&layout), class_of(&new)) {
            (0, 0) => unsafe { self.source.realloc(ptr, layout, new_size) },
            (from, to) if from == to => ptr,
            _ => unsafe {
                let block = self.alloc(new);
                if !block.is_null() {
                    block.copy_from_nonoverlapping(ptr, layout.size().min(new_size));
                    self.dealloc(ptr, layout);
                }
                block
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every size gets the smallest block that holds it.
    #[test]
    fn a_size_gets_the_smallest_block() {
        for size in 1..=LIMIT {
            let c = class_of(&Layout::from_size_align(size, 1).unwrap());
            assert!(SIZES[c] >= size && SIZES[c - 1] < size, "{size} bytes: class {c}");
        }
        assert_eq!(class_of(&Layout::from_size_align(LIMIT + 1, 1).unwrap()), 0);
        assert_eq!(class_of(&Layout::from_size_align(8, 2 * ALIGN).unwrap()), 0);
    }
}
