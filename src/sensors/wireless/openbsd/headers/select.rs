//! The sensors::wireless::openbsd::headers::select module implements
//! the /usr/include/sys/select.h header.

pub const NBBY: usize = 8;
pub const fn howmany(x: usize, y: usize) -> usize {
    (x + (y - 1)) / y
}


