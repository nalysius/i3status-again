//! The sensors::wireless::openbsd::headers::ieee80211_proto module implements
//! the /usr/include/net80211/ieee80211_proto.h header.

use libc::c_int;

pub const IEEE80211_S_INIT: c_int = 0;
pub const IEEE80211_S_SCAN: c_int = 1;
pub const IEEE80211_S_AUTH: c_int = 2;
pub const IEEE80211_S_ASSOC: c_int = 3;
pub const IEEE80211_S_RUN: c_int = 4;

pub const IEEE80211_S_MAX: c_int = IEEE80211_S_RUN + 1;
