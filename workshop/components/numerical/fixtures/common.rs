//! Synthetic exact values shared by verification and workloads.
//! Each expected value was computed in cents, independently of any decoder.

pub const CENTS: &[(&[u8], i64)] = &[
    (b"0", 0),
    (b"-0.00", 0),
    (b"+0012.35", 1235),
    (b"-0.05", -5),
    (b"1000", 100_000),
    (b"84500.1000", 8_450_010),
    (b"5e-2", 5),
    (b"-4.25E+2", -42_500),
    (b"123500e-4", 1235),
    (b"92233720368547758.05", 9_223_372_036_854_775_805),
];

pub const MALFORMED: &[&[u8]] = &[
    b"", b" ", b" 1", b"2\n", b"-", b"+", b"1.", b".5", b".", b"1.2.3", b"NaN", b"-Inf", b"1_0",
    b"1,000", b"1\x00", b"\xff", b"1e", b"e1", b"2E-", b"1e1.1", b"1e++3", b"1E1e1",
];

pub const OUT_OF_RANGE: &[&[u8]] = &[
    b"1e29",
    b"-1.2E31",
    b"1e1000",
    b"170141183460469231731687303715884105728",
];
