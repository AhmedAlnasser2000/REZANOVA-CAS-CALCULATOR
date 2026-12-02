//! The few 128-bit lane operations the SIMD kernels use (W0A-3 BIGINT2 part 2c), over 32-bit digits.
//!
//! In the SIMD WebAssembly build (`target_feature = "simd128"`) they are `core::arch::wasm32` intrinsics, all safe
//! functions: values are built from digits and read back by lane, never through raw pointers, so no `unsafe` is
//! needed. In native unit tests with 32-bit digits a scalar stand-in with the same lane semantics runs instead, so the
//! kernels' algorithms are tested on every platform.

#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
mod imp {
    use core::arch::wasm32::{
        i32x4_shuffle, u32x4, u32x4_add, u32x4_extract_lane, u32x4_min, u32x4_mul, u32x4_splat, u32x4_sub, u64x2_add,
        u64x2_extmul_high_u32x4, u64x2_extmul_low_u32x4, u64x2_extract_lane, u64x2_shr, u64x2_splat, v128, v128_and,
    };

    /// Four 32-bit lanes.
    #[derive(Clone, Copy)]
    pub struct U32x4(v128);

    /// Two 64-bit lanes.
    #[derive(Clone, Copy)]
    pub struct U64x2(v128);

    impl U32x4 {
        /// Lanes `s[0..4]`.
        #[inline(always)]
        pub fn load(s: &[u32; 4]) -> Self {
            U32x4(u32x4(s[0], s[1], s[2], s[3]))
        }

        /// `x` in every lane.
        #[inline(always)]
        pub fn splat(x: u32) -> Self {
            U32x4(u32x4_splat(x))
        }

        /// Lanes 0 and 1 of `self · o`, widened to 64 bits.
        #[inline(always)]
        pub fn mul_low(self, o: Self) -> U64x2 {
            U64x2(u64x2_extmul_low_u32x4(self.0, o.0))
        }

        /// Lanes 2 and 3 of `self · o`, widened to 64 bits.
        #[inline(always)]
        pub fn mul_high(self, o: Self) -> U64x2 {
            U64x2(u64x2_extmul_high_u32x4(self.0, o.0))
        }

        /// The four lanes.
        #[inline(always)]
        pub fn to_array(self) -> [u32; 4] {
            [
                u32x4_extract_lane::<0>(self.0),
                u32x4_extract_lane::<1>(self.0),
                u32x4_extract_lane::<2>(self.0),
                u32x4_extract_lane::<3>(self.0),
            ]
        }

        /// Lane-wise `self + o` modulo `2³²`.
        #[inline(always)]
        pub fn wrapping_add(self, o: Self) -> Self {
            U32x4(u32x4_add(self.0, o.0))
        }

        /// Lane-wise `self − o` modulo `2³²`.
        #[inline(always)]
        pub fn wrapping_sub(self, o: Self) -> Self {
            U32x4(u32x4_sub(self.0, o.0))
        }

        /// Lane-wise `self · o` modulo `2³²`.
        #[inline(always)]
        pub fn wrapping_mul(self, o: Self) -> Self {
            U32x4(u32x4_mul(self.0, o.0))
        }

        /// Lane-wise unsigned minimum.
        #[inline(always)]
        pub fn min(self, o: Self) -> Self {
            U32x4(u32x4_min(self.0, o.0))
        }

        /// The high 32 bits of `lo`'s two lanes, then of `hi`'s.
        #[inline(always)]
        pub fn high_words(lo: U64x2, hi: U64x2) -> Self {
            U32x4(i32x4_shuffle::<1, 3, 5, 7>(lo.0, hi.0))
        }

        /// The lanes in reverse order.
        #[inline(always)]
        pub fn reversed(self) -> Self {
            U32x4(i32x4_shuffle::<3, 2, 1, 0>(self.0, self.0))
        }
    }

    impl U64x2 {
        /// Both lanes zero.
        #[inline(always)]
        pub fn zero() -> Self {
            U64x2(u64x2_splat(0))
        }

        /// Lane-wise sum (wrapping; the kernels keep sums far below `2^64`).
        #[inline(always)]
        pub fn add(self, o: Self) -> Self {
            U64x2(u64x2_add(self.0, o.0))
        }

        /// Each lane's low 32 bits.
        #[inline(always)]
        pub fn low_halves(self) -> Self {
            U64x2(v128_and(self.0, u64x2_splat(0xffff_ffff)))
        }

        /// Each lane's high 32 bits.
        #[inline(always)]
        pub fn high_halves(self) -> Self {
            U64x2(u64x2_shr(self.0, 32))
        }

        /// Lane 0.
        #[inline(always)]
        pub fn lane0(self) -> u64 {
            u64x2_extract_lane::<0>(self.0)
        }

        /// Lane 1.
        #[inline(always)]
        pub fn lane1(self) -> u64 {
            u64x2_extract_lane::<1>(self.0)
        }
    }
}

#[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
mod imp {
    //! The scalar stand-in for native tests: the same lane semantics on arrays.

    /// Four 32-bit lanes.
    #[derive(Clone, Copy)]
    pub struct U32x4([u32; 4]);

    /// Two 64-bit lanes.
    #[derive(Clone, Copy)]
    pub struct U64x2([u64; 2]);

    impl U32x4 {
        /// Lanes `s[0..4]`.
        pub fn load(s: &[u32; 4]) -> Self {
            U32x4(*s)
        }

        /// `x` in every lane.
        pub fn splat(x: u32) -> Self {
            U32x4([x; 4])
        }

        /// Lanes 0 and 1 of `self · o`, widened to 64 bits.
        pub fn mul_low(self, o: Self) -> U64x2 {
            U64x2([0, 1].map(|k| u64::from(self.0[k]) * u64::from(o.0[k])))
        }

        /// Lanes 2 and 3 of `self · o`, widened to 64 bits.
        pub fn mul_high(self, o: Self) -> U64x2 {
            U64x2([2, 3].map(|k| u64::from(self.0[k]) * u64::from(o.0[k])))
        }

        /// The four lanes.
        pub fn to_array(self) -> [u32; 4] {
            self.0
        }

        /// Lane-wise `self + o` modulo `2³²`.
        pub fn wrapping_add(self, o: Self) -> Self {
            U32x4(core::array::from_fn(|k| self.0[k].wrapping_add(o.0[k])))
        }

        /// Lane-wise `self − o` modulo `2³²`.
        pub fn wrapping_sub(self, o: Self) -> Self {
            U32x4(core::array::from_fn(|k| self.0[k].wrapping_sub(o.0[k])))
        }

        /// Lane-wise `self · o` modulo `2³²`.
        pub fn wrapping_mul(self, o: Self) -> Self {
            U32x4(core::array::from_fn(|k| self.0[k].wrapping_mul(o.0[k])))
        }

        /// Lane-wise unsigned minimum.
        pub fn min(self, o: Self) -> Self {
            U32x4(core::array::from_fn(|k| self.0[k].min(o.0[k])))
        }

        /// The high 32 bits of `lo`'s two lanes, then of `hi`'s.
        pub fn high_words(lo: U64x2, hi: U64x2) -> Self {
            U32x4([lo.0[0], lo.0[1], hi.0[0], hi.0[1]].map(|x| (x >> 32) as u32))
        }

        /// The lanes in reverse order.
        pub fn reversed(self) -> Self {
            U32x4([self.0[3], self.0[2], self.0[1], self.0[0]])
        }
    }

    impl U64x2 {
        /// Both lanes zero.
        pub fn zero() -> Self {
            U64x2([0; 2])
        }

        /// Lane-wise sum (wrapping, as the instruction does).
        pub fn add(self, o: Self) -> Self {
            U64x2([self.0[0].wrapping_add(o.0[0]), self.0[1].wrapping_add(o.0[1])])
        }

        /// Each lane's low 32 bits.
        pub fn low_halves(self) -> Self {
            U64x2(self.0.map(|x| x & 0xffff_ffff))
        }

        /// Each lane's high 32 bits.
        pub fn high_halves(self) -> Self {
            U64x2(self.0.map(|x| x >> 32))
        }

        /// Lane 0.
        pub fn lane0(self) -> u64 {
            self.0[0]
        }

        /// Lane 1.
        pub fn lane1(self) -> u64 {
            self.0[1]
        }
    }
}

pub use imp::{U32x4, U64x2};
