//! The sensors::wireless::openbsd::headers::ieee80211_ioctl module implements
//! the /usr/include/net80211/ieee80211_ioctl.h header.

use super::ieee80211::{
    IEEE80211_ADDR_LEN, IEEE80211_NWID_LEN, IEEE80211_RATE_MAXSIZE, IEEE80211_WEP_NKID,
};
use libc::{IFNAMSIZ, c_char, c_int, c_uint, size_t};

const NBBY: usize = 8;
const fn howmany(x: usize, y: usize) -> usize {
    (x + (y - 1)) / y
}

#[repr(C)]
pub struct ieee80211_stats {
    pub is_rx_badversion: u32,
    pub is_rx_tooshort: u32,
    pub is_rx_wrongbss: u32,
    pub is_rx_dup: u32,
    pub is_rx_wrongdir: u32,
    pub is_rx_mcastecho: u32,
    pub is_rx_notassoc: u32,
    pub is_rx_nowep: u32,
    pub is_rx_unencrypted: u32,
    pub is_rx_wepfail: u32,
    pub is_rx_decap: u32,
    pub is_rx_mgtdiscard: u32,
    pub is_rx_ctl: u32,
    pub is_rx_rstoobig: u32,
    pub is_rx_elem_missing: u32,
    pub is_rx_elem_toobig: u32,
    pub is_rx_elem_toosmall: u32,
    pub is_rx_badchan: u32,
    pub is_rx_chanmismatch: u32,
    pub is_rx_nodealloc: u32,
    pub is_rx_ssidmismatch: u32,
    pub is_rx_auth_unsupported: u32,
    pub is_rx_auth_fail: u32,
    pub is_rx_assoc_bss: u32,
    pub is_rx_assoc_notauth: u32,
    pub is_rx_assoc_capmismatch: u32,
    pub is_rx_assoc_norate: u32,
    pub is_rx_deauth: u32,
    pub is_rx_disassoc: u32,
    pub is_rx_badsubtype: u32,
    pub is_rx_nombuf: u32,
    pub is_rx_decryptcrc: u32,
    pub is_rx_ahdemo_mgt: u32,
    pub is_rx_bad_auth: u32,
    pub is_tx_nombuf: u32,
    pub is_tx_nonode: u32,
    pub is_tx_unknownmgt: u32,
    pub is_scan_active: u32,
    pub is_scan_passive: u32,
    pub is_node_timeout: u32,
    pub is_crypto_nomem: u32,
    pub is_rx_assoc_badrsnie: u32,
    pub is_rx_unauth: u32,
    pub is_tx_noauth: u32,
    pub is_rx_eapol_key: u32,
    pub is_rx_eapol_replay: u32,
    pub is_rx_eapol_badmic: u32,
    pub is_rx_remmicfail: u32,
    pub is_rx_locmicfail: u32,
    pub is_tkip_replays: u32,
    pub is_tkip_icv_errs: u32,
    pub is_ccmp_replays: u32,
    pub is_cmac_replays: u32,
    pub is_cmac_icv_errs: u32,
    pub is_pbac_errs: u32,
    pub is_ht_nego_no_mandatory_mcs: u32,
    pub is_ht_nego_no_basic_mcs: u32,
    pub is_ht_nego_bad_crypto: u32,
    pub is_ht_prot_change: u32,
    pub is_ht_rx_ba_agreements: u32,
    pub is_ht_tx_ba_agreements: u32,
    pub is_ht_rx_frame_below_ba_winstart: u32,
    pub is_ht_rx_frame_above_ba_winend: u32,
    pub is_ht_rx_ba_window_slide: u32,
    pub is_ht_rx_ba_window_jump: u32,
    pub is_ht_rx_ba_no_buf: u32,
    pub is_ht_rx_ba_frame_lost: u32,
    pub is_ht_rx_ba_window_gap_timeout: u32,
    pub is_ht_rx_ba_timeout: u32,
    pub is_ht_tx_ba_timeout: u32,
    pub is_vht_nego_no_mandatory_mcs: u32,
    pub is_vht_nego_no_basic_mcs: u32,
}

#[repr(C)]
pub struct ieee80211_nwid {
    pub i_len: u8,
    pub i_nwid: [u8; IEEE80211_NWID_LEN as usize],
}

// The The ieee80211_nwkey.i_key field is an anonymous structure.
// This struc is defined to replace the anonymous struct.
#[repr(C)]
pub struct ieee80211_nwkey_ikey {
    pub i_keylen: c_int,
    pub i_keydat: *mut u8,
}

#[repr(C)]
pub struct ieee80211_nwkey {
    pub i_name: [c_char; IFNAMSIZ],
    pub i_wepon: c_int,
    pub i_defkid: c_int,
    pub i_key: [ieee80211_nwkey_ikey; IEEE80211_WEP_NKID as usize],
}

pub const IEEE80211_NWKEY_OPEN: c_int = 0;
pub const IEEE80211_NWKEY_WEP: c_int = 1;
pub const IEEE80211_NWKEY_EAP: c_int = 2;
pub const IEEE80211_NWKEY_PERSIST: c_int = 0x100;

#[repr(C)]
pub struct ieee80211_power {
    pub i_name: [c_char; IFNAMSIZ],
    pub i_enabled: c_int,
    pub i_maxsleep: c_int,
}

pub const IEEE80211_AUTH_NONE: c_int = 0;
pub const IEEE80211_AUTH_OPEN: c_int = 1;
pub const IEEE80211_AUTH_SHARED: c_int = 2;

#[repr(C)]
pub struct ieee80211chanreq {
    pub i_name: [c_char; IFNAMSIZ],
    pub i_channel: u16,
}

#[repr(C)]
pub struct ieee80211_chaninfo {
    pub ic_freq: u16,
    pub ic_flags: u16,
}

pub const IEEE80211_CHANINFO_2GHZ: c_int = 0x0080;
pub const IEEE80211_CHANINFO_5GHZ: c_int = 0x0100;
pub const IEEE80211_CHANINFO_PASSIVE: c_int = 0x0200;

#[repr(C)]
pub struct ieee80211_chanreq_all {
    pub i_name: [c_char; IFNAMSIZ],
    pub i_chans: *mut ieee80211_chaninfo,
}

pub const IEEE80211_CHAN_ANY: c_int = 0xffff;

#[repr(C)]
pub struct ieee80211_bssid {
    pub i_name: [c_char; IFNAMSIZ],
    pub i_bssid: [u8; IEEE80211_ADDR_LEN as usize],
}

#[repr(C)]
pub struct ieee80211_txpower {
    pub i_name: [c_char; IFNAMSIZ],
    pub i_mode: c_int,
    pub i_val: i16,
}

pub const IEEE80211_TXPOWER_MODE_FIXED: c_int = 0;
pub const IEEE80211_TXPOWER_MODE_AUTO: c_int = 1;

#[repr(C)]
pub struct ieee80211_wpapsk {
    pub i_name: [c_char; IFNAMSIZ],
    pub i_enabled: c_int,
    pub i_psk: [u8; 32],
}

pub const IEEE80211_WPA_PROTO_WPA1: c_int = 0x01;
pub const IEEE80211_WPA_PROTO_WPA2: c_int = 0x02;

pub const IEEE80211_WPA_CIPHER_NONE: c_int = 0x00;
pub const IEEE80211_WPA_CIPHER_USEGROUP: c_int = 0x01;
pub const IEEE80211_WPA_CIPHER_WEP40: c_int = 0x02;
pub const IEEE80211_WPA_CIPHER_TKIP: c_int = 0x04;
pub const IEEE80211_WPA_CIPHER_CCMP: c_int = 0x08;
pub const IEEE80211_WPA_CIPHER_WEP104: c_int = 0x10;
pub const IEEE80211_WPA_CIPHER_BIP: c_int = 0x20;

pub const IEEE80211_WPA_AKM_PSK: c_int = 0x01;
pub const IEEE80211_WPA_AKM_8021X: c_int = 0x02;
pub const IEEE80211_WPA_AKM_SHA256_PSK: c_int = 0x04;
pub const IEEE80211_WPA_AKM_SHA256_8021X: c_int = 0x08;
pub const IEEE80211_WPA_AKM_SAE: c_int = 0x10;

#[repr(C)]
pub struct ieee80211_wpaparams {
    pub i_name: [c_char; IFNAMSIZ],
    pub i_enabled: c_int,
    pub i_protos: c_uint,
    pub i_akms: c_uint,
    pub i_ciphers: c_uint,
    pub i_groupcipher: c_uint,
}

#[repr(C)]
pub struct ieee80211_keyavail {
    pub i_name: [c_char; IFNAMSIZ],
    pub i_macaddr: [u8; IEEE80211_ADDR_LEN as usize],
    pub i_key: [u8; 32],
    pub i_lifetime: u32,
}

#[repr(C)]
pub struct ieee80211_keyrun {
    pub i_name: [c_char; IFNAMSIZ],
    pub i_macaddr: [u8; IEEE80211_ADDR_LEN as usize],
}

pub const IEEE80211_SCAN_TIMEOUT: c_int = 30;

#[repr(C)]
pub struct ieee80211_join {
    pub i_len: u8,
    pub i_nwid: [u8; IEEE80211_NWID_LEN as usize],
    pub i_flags: u32,
    pub i_wpaparams: ieee80211_wpaparams,
    pub i_wpapsk: ieee80211_wpapsk,
    pub i_nwkey: ieee80211_nwkey,
}

#[repr(C)]
pub struct ieee80211_joinreq_all {
    pub ja_ifname: [c_char; IFNAMSIZ],
    pub ja_nodes: c_int,
    pub ja_size: size_t,
    pub ja_node: *mut ieee80211_join,
}

pub const IEEE80211_JOIN_SHOW: c_int = 0x01;
pub const IEEE80211_JOIN_FOUND: c_int = 0x02;
pub const IEEE80211_JOIN_DEL: c_int = 0x04;
pub const IEEE80211_JOIN_NWKEY: c_int = 0x08;
pub const IEEE80211_JOIN_WPA: c_int = 0x10;
pub const IEEE80211_JOIN_WPAPSK: c_int = 0x20;
pub const IEEE80211_JOIN_8021X: c_int = 0x40;
pub const IEEE80211_JOIN_ANY: c_int = 0x80;
pub const IEEE80211_JOIN_DEL_ALL: c_int = 0x100;

#[repr(C)]
pub struct ieee80211_nodereq {
    pub nr_ifname: [c_char; IFNAMSIZ],
    pub nr_macaddr: [u8; IEEE80211_ADDR_LEN as usize],
    pub nr_bssid: [u8; IEEE80211_ADDR_LEN as usize],
    pub nr_nwid_len: u8,
    pub nr_nwid: [u8; IEEE80211_NWID_LEN as usize],
    pub nr_channel: u16,
    pub nr_chan_flags: u16,
    pub nr_nrates: [u8; IEEE80211_RATE_MAXSIZE as usize],
    pub nr_rssi: i8,
    pub nr_max_rssi: i8,
    pub nr_tstamp: [u8; 8],
    pub nr_intval: u16,
    pub nr_capinfo: u16,
    pub nr_erp: u8,
    pub nr_pwrsave: u8,
    pub nr_associd: u16,
    pub nr_txseq: u16,
    pub nr_rxseq: u16,
    pub nr_fails: u32,
    pub nr_inact: u32,
    pub nr_txrate: u8,
    pub nr_state: u16,
    pub nr_rsnprotos: c_uint,
    pub nr_rsnciphers: c_uint,
    pub nr_rsnakms: c_uint,
    pub nr_flags: u8,
    pub nr_htcaps: u16,
    // Original size is howmany(80, NBBY)
    // Defined in sys/select.h and sys/param.h.
    pub nr_rxmcs: [u8; howmany(80, NBBY)],
    pub nr_max_rxrate: u16,
    pub nr_tx_mcs_set: u8,
    pub nr_txmcs: u8,
    pub nr_vht_ss: u8,
    pub nr_assoc_fail: u32,
}

pub const IEEE80211_NODEREQ_STA: c_int = 0x00;
pub const IEEE80211_NODEREQ_AP: c_int = 0x01;
pub const IEEE80211_NODEREQ_AP_BSS: c_int = 0x01;
pub const IEEE80211_NODEREQ_COPY: c_int = 0x01;
pub const IEEE80211_NODEREQ_HT: c_int = 0x01;
pub const IEEE80211_NODEREQ_VHT: c_int = 0x01;

pub const IEEE80211_NODEREQ_ASSOCFAIL_CHAN: c_int = 0x01;
pub const IEEE80211_NODEREQ_ASSOCFAIL_IBSS: c_int = 0x02;
pub const IEEE80211_NODEREQ_ASSOCFAIL_PRIVACY: c_int = 0x04;
pub const IEEE80211_NODEREQ_ASSOCFAIL_BASIC_RATE: c_int = 0x08;
pub const IEEE80211_NODEREQ_ASSOCFAIL_ESSID: c_int = 0x10;
pub const IEEE80211_NODEREQ_ASSOCFAIL_BSSID: c_int = 0x20;
pub const IEEE80211_NODEREQ_ASSOCFAIL_WPA_PROTO: c_int = 0x40;
pub const IEEE80211_NODEREQ_ASSOCFAIL_WPA_KEY: c_int = 0x80;
pub const IEEE80211_NODEREQ_ASSOCFAIL_CSA: c_int = 0x100;

#[repr(C)]
pub struct ieee80211_nodereq_all {
    pub na_ifname: [c_char; IFNAMSIZ],
    pub na_nodes: c_int,
    pub na_size: size_t,
    pub na_node: *mut ieee80211_nodereq,
    pub na_flags: u8,
}

pub const IEEE80211_F_HIDENWID: c_int = 0x00000001;
pub const IEEE80211_F_NOBRIDGE: c_int = 0x00000002;
pub const IEEE80211_F_HOSTAPMASK: c_int = 0x00000003;
pub const IEEE80211_F_STAYAUTH: c_int = 0x00000004;
pub const IEEE80211_F_NOMIMO: c_int = 0x00000008;
pub const IEEE80211_F_UAPSD: c_int = 0x00000010;

#[repr(C)]
pub struct ieee80211_flags {
    pub f_name: *const char,
    pub f_flag: c_uint,
}
