//! Single-threaded Linux measurement executable only.
use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::Cell,
};
#[derive(Default, Copy, Clone)]
struct Stats {
    allocations: usize,
    live: usize,
    peak: usize,
}
thread_local! {
 static STATS:Cell<Stats>=Cell::default();
 static RECEIPT:Cell<u64>=const {Cell::new(0)};
}
fn count(old: usize, new: usize) {
    STATS.with(|cell| {
        let mut s = cell.get();
        s.allocations += usize::from(new > 0);
        s.live = s.live.saturating_sub(old) + new;
        s.peak = s.peak.max(s.live);
        cell.set(s)
    });
}
struct Meter;
#[global_allocator]
static METER: Meter = Meter;
// SAFETY: forward all arguments and results unchanged. Accounting uses only
// fixed-size thread local cells with no destructor or recursive allocation.
unsafe impl GlobalAlloc for Meter {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let p = unsafe { System.alloc(l) };
        if !p.is_null() {
            count(0, l.size())
        }
        p
    }
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        let p = unsafe { System.alloc_zeroed(l) };
        if !p.is_null() {
            count(0, l.size())
        }
        p
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) };
        count(l.size(), 0)
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        let q = unsafe { System.realloc(p, l, n) };
        if !q.is_null() {
            count(l.size(), n)
        }
        q
    }
}
#[cfg(not(all(target_os = "linux", target_pointer_width = "64")))]
compile_error!("requires Linux LP64");
pub fn now() -> u64 {
    unsafe extern "C" {
        fn clock_gettime(id: i32, out: *mut i64) -> i32;
    }
    let mut t = [0i64; 2];
    // SAFETY: Linux LP64 timespec contains two signed longs, clock 1 is MONOTONIC.
    assert_eq!(unsafe { clock_gettime(1, t.as_mut_ptr()) }, 0);
    t[0] as u64 * 1_000_000_000 + t[1] as u64
}
pub fn receipt() {
    RECEIPT.set(now())
}
pub struct Trace {
    rows: Vec<(u64, u64, u64, i128)>,
    warmup: usize,
    delay: bool,
    before: usize,
    pub invalidated: usize,
}
impl Trace {
    pub fn new(limit: usize) -> Self {
        Self {
            rows: Vec::with_capacity(limit),
            warmup: std::env::var("WARMUP").unwrap().parse().unwrap(),
            delay: std::env::var_os("DELAY").is_some(),
            before: 0,
            invalidated: 0,
        }
    }
    pub fn start(&self) -> u64 {
        let t = now();
        if self.delay && self.rows.len() == self.warmup {
            std::thread::sleep(std::time::Duration::from_millis(10))
        }
        t
    }
    pub fn commit(&mut self, start: u64, value: i128) -> bool {
        let i = self.rows.len();
        assert!(i < self.rows.capacity());
        self.rows.push((RECEIPT.get(), start, now(), value));
        if i + 1 == self.warmup {
            let s = STATS.get();
            self.before = s.allocations;
            STATS.set(Stats { peak: s.live, ..s });
        }
        true
    }
    pub fn finish(self) {
        let s = STATS.get();
        let t = now();
        for _ in 0..10000 {
            std::hint::black_box(now());
        }
        let overhead = (now() - t) / 10000;
        // Repeat a full three-clock observation and contiguous row append
        // without the network or business logic. Exclude initial allocation.
        let mut probe = Self::new(10000);
        probe.delay = false;
        probe.warmup = 0;
        let t = now();
        for i in 0..10000 {
            receipt();
            let start = probe.start();
            probe.commit(start, i);
        }
        let observer = (now() - t) / 10000;
        std::hint::black_box(probe);
        println!(
            "{} {} {} {} {} {}",
            s.allocations - self.before,
            s.peak,
            s.live,
            self.invalidated,
            overhead,
            observer
        );
        for (receipt, start, end, value) in self.rows {
            println!("{receipt} {start} {end} {value}")
        }
    }
}
