# The allocator prototype (throwaway)

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- contributors: none
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-6
- verified_by_agent_family: opus-5.6
- attribution_basis: live

Kept as evidence for the numbers in `gemini-review-handoff.md`. It is not the design to ship; its known weak points are listed there (§6). The same change was made in `rezanova-integration-wasm`. Base: `main` at `66fdb7a5`.

```diff
diff --git a/crates/rezanova-equation-wasm/src/lib.rs b/crates/rezanova-equation-wasm/src/lib.rs
index 7adcd953..fce6b1fd 100644
--- a/crates/rezanova-equation-wasm/src/lib.rs
+++ b/crates/rezanova-equation-wasm/src/lib.rs
@@ -60,37 +60,108 @@ struct Watched;

 // SAFETY: every method forwards to the system allocator with the caller's own arguments and only records whether
 // it returned null.
+/// PROTOTYPE, single-threaded WebAssembly only: blocks of up to 1 KiB come from free lists, one per 16 bytes of size.
+struct Small {
+    free: core::cell::UnsafeCell<[*mut u8; 65]>,
+    next: core::cell::UnsafeCell<(usize, usize)>,
+}
+unsafe impl Sync for Small {}
+static SMALL: Small = Small {
+    free: core::cell::UnsafeCell::new([core::ptr::null_mut(); 65]),
+    next: core::cell::UnsafeCell::new((0, 0)),
+};
+#[inline(always)]
+fn class(layout: &Layout) -> usize {
+    if layout.size() <= 1024 && layout.align() <= 16 { layout.size().div_ceil(16) } else { 0 }
+}
+#[cold]
+unsafe fn carve(c: usize) -> *mut u8 {
+    unsafe {
+        let next = &mut *SMALL.next.get();
+        if next.1 - next.0 < c * 16 {
+            let chunk = System.alloc(Layout::from_size_align_unchecked(65536, 16));
+            if chunk.is_null() {
+                OUT_OF_MEMORY.store(true, Ordering::Relaxed);
+                return chunk;
+            }
+            *next = (chunk as usize, chunk as usize + 65536);
+        }
+        let p = next.0;
+        next.0 += c * 16;
+        p as *mut u8
+    }
+}
 unsafe impl GlobalAlloc for Watched {
+    #[inline]
     unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
-        // SAFETY: forwarded unchanged.
-        let p = unsafe { System.alloc(layout) };
-        if p.is_null() {
-            OUT_OF_MEMORY.store(true, Ordering::Relaxed);
+        unsafe {
+            let c = class(&layout);
+            if c != 0 {
+                let head = &mut (*SMALL.free.get())[c];
+                let p = *head;
+                if p.is_null() {
+                    return carve(c);
+                }
+                *head = *(p as *mut *mut u8);
+                return p;
+            }
+            let p = System.alloc(layout);
+            if p.is_null() {
+                OUT_OF_MEMORY.store(true, Ordering::Relaxed);
+            }
+            p
         }
-        p
     }
-
+    #[inline]
     unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
-        // SAFETY: forwarded unchanged.
-        let p = unsafe { System.alloc_zeroed(layout) };
-        if p.is_null() {
-            OUT_OF_MEMORY.store(true, Ordering::Relaxed);
+        unsafe {
+            if class(&layout) != 0 {
+                let p = self.alloc(layout);
+                if !p.is_null() {
+                    core::ptr::write_bytes(p, 0, layout.size());
+                }
+                return p;
+            }
+            let p = System.alloc_zeroed(layout);
+            if p.is_null() {
+                OUT_OF_MEMORY.store(true, Ordering::Relaxed);
+            }
+            p
         }
-        p
     }
-
+    #[inline]
     unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
-        // SAFETY: forwarded unchanged.
-        unsafe { System.dealloc(ptr, layout) }
+        unsafe {
+            let c = class(&layout);
+            if c == 0 {
+                return System.dealloc(ptr, layout);
+            }
+            let head = &mut (*SMALL.free.get())[c];
+            *(ptr as *mut *mut u8) = *head;
+            *head = ptr;
+        }
     }
-
     unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
-        // SAFETY: forwarded unchanged.
-        let p = unsafe { System.realloc(ptr, layout, new_size) };
-        if p.is_null() {
-            OUT_OF_MEMORY.store(true, Ordering::Relaxed);
+        unsafe {
+            let new = Layout::from_size_align_unchecked(new_size, layout.align());
+            let (from, to) = (class(&layout), class(&new));
+            if from == 0 && to == 0 {
+                let p = System.realloc(ptr, layout, new_size);
+                if p.is_null() {
+                    OUT_OF_MEMORY.store(true, Ordering::Relaxed);
+                }
+                return p;
+            }
+            if from == to {
+                return ptr;
+            }
+            let p = self.alloc(new);
+            if !p.is_null() {
+                core::ptr::copy_nonoverlapping(ptr, p, layout.size().min(new_size));
+                self.dealloc(ptr, layout);
+            }
+            p
         }
-        p
     }
 }

```
