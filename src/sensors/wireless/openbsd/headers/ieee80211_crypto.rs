//! The sensors::wireless::openbsd::headers::ieee80211_crypto module implements
//! the /usr/include/net80211/ieee80211_crypto.h header.

use libc::{c_int, c_uint};

pub const IEEE80211_CIPHER_NONE: c_uint = 0x00000000;
pub const IEEE80211_CIPHER_USEGROUP: c_uint = 0x00000001;
pub const IEEE80211_CIPHER_WEP40: c_uint = 0x00000002;
pub const IEEE80211_CIPHER_TKIP: c_uint = 0x00000004;
pub const IEEE80211_CIPHER_CCMP: c_uint = 0x00000008;
pub const IEEE80211_CIPHER_WEP104: c_uint = 0x00000010;
pub const IEEE80211_CIPHER_BIP: c_uint = 0x00000020;

pub const IEEE80211_AKM_NONE: c_uint = 0x00000000;
pub const IEEE80211_AKM_8021X: c_uint = 0x00000001;
pub const IEEE80211_AKM_PSK: c_uint = 0x00000002;
pub const IEEE80211_AKM_SHA256_8021X: c_uint = 0x00000004;
pub const IEEE80211_AKM_SHA256_PSK: c_uint = 0x00000008;
pub const IEEE80211_AKM_SHAE: c_uint = 0x00000010;

pub const IEEE80211_TKIP_HDRLEN: c_int = 8;
pub const IEEE80211_TKIP_MICLEN: c_int = 8;
pub const IEEE80211_TKIP_ICVLEN: c_int = 4;
pub const IEEE80211_CCMP_HDRLEN: c_int = 8;
pub const IEEE80211_CCMP_MICLEN: c_int = 8;

pub const IEEE80211_PMK_LEN: c_int = 32;
