#![allow(non_camel_case_types)]
//! The sensors::wireless::openbsd::headers module implements the headers
//! found in OpenBSD.
//! See /usr/include/net80211/ieee80211.h and /usr/include/net80211/ieee80211_ioctl.h

pub mod ieee80211;
pub mod ieee80211_crypto;
pub mod ieee80211_ioctl;
pub mod ieee80211_proto;
pub mod ieee80211_var;
pub mod if_ether;
pub mod select;
