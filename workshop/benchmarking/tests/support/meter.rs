use serde::Serialize;
use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::Cell,
};
#[derive(Clone, Copy, Default, Debug, Serialize)]
pub struct Traffic {
    pub allocations: usize,
    pub allocated_bytes: usize,
    pub released_bytes: usize,
    pub peak_extra_bytes: usize,
}

thread_local! {
    static METER: Cell<Option<Traffic>> = const { Cell::new(None) };
}

fn account(allocated: usize, released: usize) {
    // This nonallocating counter follows the historical retained-memory test.
    let _ = METER.try_with(|cell| {
        if let Some(mut stats) = cell.get() {
            stats.allocations = stats.allocations.saturating_add(usize::from(allocated > 0));
            stats.allocated_bytes = stats.allocated_bytes.saturating_add(allocated);
            stats.released_bytes = stats.released_bytes.saturating_add(released);
            stats.peak_extra_bytes = stats
                .peak_extra_bytes
                .max(stats.allocated_bytes.saturating_sub(stats.released_bytes));
            cell.set(Some(stats));
        }
    });
}

struct Counter;

// SAFETY: Each call forwards its original pointer, sizes and layout to System.
// The meter never accesses allocated contents and neither allocates nor unwinds.
unsafe impl GlobalAlloc for Counter {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let ptr = unsafe { System.alloc(layout) };
        if !ptr.is_null() {
            account(layout.size(), 0);
        }
        ptr
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let ptr = unsafe { System.alloc_zeroed(layout) };
        if !ptr.is_null() {
            account(layout.size(), 0);
        }
        ptr
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        account(0, layout.size());
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        let result = unsafe { System.realloc(ptr, layout, size) };
        if !result.is_null() {
            account(size, layout.size());
        }
        result
    }
}

#[global_allocator]
static COUNTER: Counter = Counter;

pub fn measured<T>(run: impl FnOnce() -> T) -> (T, Traffic) {
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            METER.set(None);
        }
    }
    let _guard = Reset;
    METER.set(Some(Traffic::default()));
    let output = run();
    (output, METER.get().unwrap())
}
