use std::alloc::{alloc, handle_alloc_error, Layout};
use std::cell::Cell;
use std::marker::PhantomData;
use std::mem::size_of;
use std::ptr::NonNull;

// Dense thread-local bump allocation for never-freed nodes; addresses are stable.
const CHUNK_SIZE: usize = 1 << 22;

thread_local! {
    static BUMP: Cell<(usize, usize)> = const { Cell::new((0, 0)) };
}

fn bump_alloc(layout: Layout) -> NonNull<u8> {
    BUMP.with(|bump| {
        let (cur, end) = bump.get();
        let aligned = (cur + layout.align() - 1) & !(layout.align() - 1);
        if aligned + layout.size() <= end {
            bump.set((aligned + layout.size(), end));
            unsafe { NonNull::new_unchecked(aligned as *mut u8) }
        } else {
            let chunk_size = CHUNK_SIZE.max(layout.size() + layout.align());
            let chunk_layout = Layout::from_size_align(chunk_size, 16).unwrap();
            let chunk = unsafe { alloc(chunk_layout) };
            if chunk.is_null() {
                handle_alloc_error(chunk_layout);
            }
            let start = chunk as usize;
            let aligned = (start + layout.align() - 1) & !(layout.align() - 1);
            bump.set((aligned + layout.size(), start + chunk_size));
            unsafe { NonNull::new_unchecked(aligned as *mut u8) }
        }
    })
}

/// Allocates a non-zero-sized value in thread-local bump storage.
///
/// ```
/// use algo_lib::misc::bump_alloc::bump_new;
///
/// let ptr = bump_new(42u32);
/// assert_eq!(unsafe { *ptr.as_ptr() }, 42);
/// ```
///
/// Zero-sized types are rejected at compile time.
/// ```compile_fail
/// use algo_lib::misc::bump_alloc::bump_new;
///
/// bump_new(());
/// ```
pub fn bump_new<T>(value: T) -> NonNull<T> {
    struct AssertNonZero<T>(PhantomData<T>);
    impl<T> AssertNonZero<T> {
        const CHECK: () = assert!(
            size_of::<T>() > 0,
            "bump_new requires a non-zero-sized type"
        );
    }
    let () = AssertNonZero::<T>::CHECK;

    let ptr = bump_alloc(Layout::new::<T>()).cast::<T>();
    unsafe { ptr.as_ptr().write(value) };
    ptr
}

#[cfg(test)]
mod tests {
    use super::bump_alloc;
    use rand::{Rng, SeedableRng};
    use rand_chacha::ChaCha8Rng;
    use std::alloc::Layout;

    #[test]
    fn layouts_are_aligned_and_do_not_overlap() {
        let mut r = ChaCha8Rng::seed_from_u64(21);
        let mut blocks: Vec<(usize, usize, u8)> = Vec::new();
        for i in 0..3000 {
            let align = 1usize << r.gen_range(0..7);
            let size = if i % 500 == 499 {
                (1 << 22) + r.gen_range(0..100)
            } else {
                r.gen_range(1..5000)
            };
            let p = bump_alloc(Layout::from_size_align(size, align).unwrap());
            let addr = p.as_ptr() as usize;
            assert_eq!(addr % align, 0);
            let tag = (i % 251) as u8;
            unsafe { std::ptr::write_bytes(p.as_ptr(), tag, size) };
            blocks.push((addr, size, tag));
        }
        for &(addr, size, tag) in &blocks {
            let s = unsafe { std::slice::from_raw_parts(addr as *const u8, size) };
            assert!(s.iter().all(|&b| b == tag));
        }
    }
}
