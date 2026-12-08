//! The sensors::wireless::openbsd::headers::ieee80211_var module implements
//! the /usr/include/net80211/ieee80211_var.h header.

use libc::{c_int, c_uint};

pub const IEEE80211_CHAN_MAX: c_int = 255;
pub const IEEE80211_CHAN_ANY: c_int = 0xffff;

pub const IEEE80211_TXPOWER_MAX: c_int = 100;
pub const IEEE80211_TXPOWER_MIN: c_int = -50;

pub const IEEE80211_RSSI_THRES_2GHZ: c_int = -60;
pub const IEEE80211_RSSI_THRES_5GHZ: c_int = -70;
pub const IEEE80211_RSSI_THRES_RATIO_2GHZ: c_int = 60;
pub const IEEE80211_RSSI_THRES_RATIO_5GHZ: c_int = 50;

pub const IEEE80211_BGSCAN_FAIL_MAX_: c_int = 512;

pub const IEEE80211_BEACON_MISS_THRES_: c_int = 30;

pub const IEEE80211_T_DS: c_int = 0;
pub const IEEE80211_T_OFDM: c_int = 1;
pub const IEEE80211_T_XR: c_int = 2;

pub const IEEE80211_T_CCK: c_int = IEEE80211_T_DS;

pub const IEEE80211_MODE_AUTO: c_int = 0;
pub const IEEE80211_MODE_11A: c_int = 1;
pub const IEEE80211_MODE_11B: c_int = 2;
pub const IEEE80211_MODE_11G: c_int = 3;
pub const IEEE80211_MODE_11N: c_int = 4;
pub const IEEE80211_MODE_11AC: c_int = 5;
pub const IEEE80211_MODE_11AX: c_int = 6;

pub const IEEE80211_MODE_MAX: c_int = IEEE80211_MODE_11AX + 1;

pub const IEEE80211_M_STA: c_int = 1;
pub const IEEE80211_M_IBSS: c_int = 0;
pub const IEEE80211_M_AHDEMO: c_int = 3;
pub const IEEE80211_M_HOSTAP: c_int = 6;
pub const IEEE80211_M_MONITOR: c_int = 8;

pub const IEEE80211_PROT_NONE: c_int = 0;
pub const IEEE80211_PROT_CTSONLY: c_int = 1;
pub const IEEE80211_PROT_RTSCTS: c_int = 2;

pub struct ieee80211_channel {
    pub ic_freq: u16,
    pub ic_flags: u16,
    pub ic_xflags: u32,
}

pub const IEEE80211_CHAN_CCK: c_int = 0x0020;
pub const IEEE80211_CHAN_OFDM: c_int = 0x0040;
pub const IEEE80211_CHAN_2GHZ: c_int = 0x0080;
pub const IEEE80211_CHAN_5GHZ: c_int = 0x0100;
pub const IEEE80211_CHAN_PASSIVE: c_int = 0x0200;
pub const IEEE80211_CHAN_DYN: c_int = 0x0400;
pub const IEEE80211_CHAN_XR: c_int = 0x1000;
pub const IEEE80211_CHAN_HT: c_int = 0x2000;
pub const IEEE80211_CHAN_VHT: c_int = 0x4000;
pub const IEEE80211_CHAN_40MHZ: c_int = 0x8000;

pub const IEEE80211_CHANX_80MHZ: c_int = 0x00000001;
pub const IEEE80211_CHANX_160MHZ: c_int = 0x00000002;
pub const IEEE80211_CHANX_HE: c_int = 0x00000004;

pub const IEEE80211_CHAN_A: c_int = IEEE80211_CHAN_5GHZ | IEEE80211_CHAN_OFDM;
pub const IEEE80211_CHAN_B: c_int = IEEE80211_CHAN_2GHZ | IEEE80211_CHAN_CCK;
pub const IEEE80211_CHAN_PUREG: c_int = IEEE80211_CHAN_2GHZ | IEEE80211_CHAN_OFDM;
pub const IEEE80211_CHAN_G: c_int = IEEE80211_CHAN_2GHZ | IEEE80211_CHAN_DYN;

pub const IEEE80211_DEFRAG_SIZE: c_int = 3;

pub const IEEE80211_PROTO_NONE: c_int = 0;
pub const IEEE80211_PROTO_RSN: c_int = 1 << 0;
pub const IEEE80211_PROTO_WPA: c_int = 1 << 1;

pub const IEEE80211_SCAN_UNLOCKED: c_int = 0x0;
pub const IEEE80211_SCAN_LOCKED: c_int = 0x1;
pub const IEEE80211_SCAN_REQUEST: c_int = 0x2;
pub const IEEE80211_SCAN_RESUME: c_int = 0x4;

pub const IEEE80211_GROUP_NKID: c_int = 6;

pub const IEEE80211_F_ASCAN: c_uint = 0x00000001;
pub const IEEE80211_F_SIBSS: c_uint = 0x00000002;
pub const IEEE80211_F_WEPON: c_uint = 0x00000100;
pub const IEEE80211_F_IBSSON: c_uint = 0x00000200;
pub const IEEE80211_F_PMGTON: c_uint = 0x00000400;
pub const IEEE80211_F_DESBSSID: c_uint = 0x00000800;
pub const IEEE80211_F_ROAMING: c_uint = 0x00002000;
pub const IEEE80211_F_TXPMGT: c_uint = 0x0018000;
pub const IEEE80211_F_TXPOW_OFF: c_uint = 0x00000000;
pub const IEEE80211_F_TXPOW_FIXED: c_uint = 0x00008000;
pub const IEEE80211_F_TXPOW_AUTO: c_uint = 0x00010000;
pub const IEEE80211_F_SHSLOT: c_uint = 0x00020000;
pub const IEEE80211_F_SHPREAMBLE: c_uint = 0x00040000;
pub const IEEE80211_F_QOS: c_uint = 0x00080000;
pub const IEEE80211_F_USEPROT: c_uint = 0x00100000;
pub const IEEE80211_F_RSNON: c_uint = 0x00200000;
pub const IEEE80211_F_PSK: c_uint = 0x00400000;
pub const IEEE80211_F_COUNTERM: c_uint = 0x00800000;
pub const IEEE80211_F_MFPR: c_uint = 0x01000000;
pub const IEEE80211_F_HTON: c_uint = 0x02000000;
pub const IEEE80211_F_PBAR: c_uint = 0x04000000;
pub const IEEE80211_F_BGSCAN: c_uint = 0x08000000;
pub const IEEE80211_F_AUTO_JOIN: c_uint = 0x10000000;
pub const IEEE80211_F_VHTON: c_uint = 0x20000000;
pub const IEEE80211_F_HEON: c_uint = 0x40000000;

pub const IEEE80211_F_TX_MGMT_ONLY: c_int = 0x00000001;

pub const IEEE80211_C_WEP: c_int = 0x00000001;
pub const IEEE80211_C_IBSS: c_int = 0x00000002;
pub const IEEE80211_C_PMGT: c_int = 0x00000004;
pub const IEEE80211_C_HOSTAP: c_int = 0x00000008;
pub const IEEE80211_C_AHDEMO: c_int = 0x00000010;
pub const IEEE80211_C_APPMGT: c_int = 0x00000020;
pub const IEEE80211_C_TXPMGT: c_int = 0x00000040;
pub const IEEE80211_C_SHSLOT: c_int = 0x00000080;
pub const IEEE80211_C_SHPREAMBLE: c_int = 0x00000100;
pub const IEEE80211_C_MONITOR: c_int = 0x00000200;
pub const IEEE80211_C_SCANALL: c_int = 0x00000400;
pub const IEEE80211_C_QOS: c_int = 0x00000800;
pub const IEEE80211_C_RSN: c_int = 0x00001000;
pub const IEEE80211_C_MFP: c_int = 0x00002000;
pub const IEEE80211_C_RAWCTL: c_int = 0x00004000;
pub const IEEE80211_C_SCANALLBAND: c_int = 0x00008000;
pub const IEEE80211_C_TX_AMPDU: c_int = 0x00010000;
pub const IEEE80211_C_ADDBA_OFFLOAD: c_int = 0x00020000;

pub const IEEE80211_F_DOSORT: c_int = 0x00000001;
pub const IEEE80211_F_DOFRATE: c_int = 0x00000002;
pub const IEEE80211_F_DONEGO: c_int = 0x00000004;
pub const IEEE80211_F_DODEL: c_int = 0x00000008;
