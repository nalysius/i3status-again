//! The sensors::wireless::openbsd::headers::ieee80211 module implements
//! the /usr/include/net80211/ieee80211.h header.

use libc::{c_int, c_uint};

/// Size of 801.11 address
pub const IEEE80211_ADDR_LEN: c_int = 6;

/// Generic definitions for IEEE 802.11 frames.
#[repr(C, packed)]
pub struct ieee80211_frame {
    pub i_fc: [u8; 2],
    pub i_dur: [u8; 2],
    pub i_addr1: [u8; IEEE80211_ADDR_LEN as usize],
    pub i_addr2: [u8; IEEE80211_ADDR_LEN as usize],
    pub i_addr3: [u8; IEEE80211_ADDR_LEN as usize],
    pub i_seq: [u8; 2],
}

#[repr(C, packed)]
pub struct ieee80211_qosframe {
    pub i_fc: [u8; 2],
    pub i_dur: [u8; 2],
    pub i_addr1: [u8; IEEE80211_ADDR_LEN as usize],
    pub i_addr2: [u8; IEEE80211_ADDR_LEN as usize],
    pub i_addr3: [u8; IEEE80211_ADDR_LEN as usize],
    pub i_seq: [u8; 2],
    pub i_qos: [u8; 2],
}

#[repr(C, packed)]
pub struct ieee80211_htframe {
    pub i_fc: [u8; 2],
    pub i_dur: [u8; 2],
    pub i_addr1: [u8; IEEE80211_ADDR_LEN as usize],
    pub i_addr2: [u8; IEEE80211_ADDR_LEN as usize],
    pub i_addr3: [u8; IEEE80211_ADDR_LEN as usize],
    pub i_seq: [u8; 2],
    pub i_qos: [u8; 2],
    pub i_ht: [u8; 4],
}

#[repr(C, packed)]
pub struct ieee80211_frame_addr4 {
    pub i_fc: [u8; 2],
    pub i_dur: [u8; 2],
    pub i_addr1: [u8; IEEE80211_ADDR_LEN as usize],
    pub i_addr2: [u8; IEEE80211_ADDR_LEN as usize],
    pub i_addr3: [u8; IEEE80211_ADDR_LEN as usize],
    pub i_seq: [u8; 2],
    pub i_addr4: [u8; IEEE80211_ADDR_LEN as usize],
}

#[repr(C, packed)]
pub struct ieee80211_qosframe_addr4 {
    pub i_fc: [u8; 2],
    pub i_dur: [u8; 2],
    pub i_addr1: [u8; IEEE80211_ADDR_LEN as usize],
    pub i_addr2: [u8; IEEE80211_ADDR_LEN as usize],
    pub i_addr3: [u8; IEEE80211_ADDR_LEN as usize],
    pub i_seq: [u8; 2],
    pub i_addr4: [u8; IEEE80211_ADDR_LEN as usize],
    pub i_qos: [u8; 2],
}

#[repr(C, packed)]
pub struct ieee80211_htframe_addr4 {
    pub i_fc: [u8; 2],
    pub i_dur: [u8; 2],
    pub i_addr1: [u8; IEEE80211_ADDR_LEN as usize],
    pub i_addr2: [u8; IEEE80211_ADDR_LEN as usize],
    pub i_addr3: [u8; IEEE80211_ADDR_LEN as usize],
    pub i_seq: [u8; 2],
    pub i_addr4: [u8; IEEE80211_ADDR_LEN as usize],
    pub i_qos: [u8; 2],
    pub i_ht: [u8; 4],
}

pub const IEEE80211_MAX_FRAME_HDR_LEN: usize = std::mem::size_of::<ieee80211_htframe_addr4>();

pub const IEEE80211_FC0_VERSION_MASK: c_int = 0x03;
pub const IEEE80211_FC0_VERSION_SHIFT: c_int = 0;
pub const IEEE80211_FC0_VERSION_0: c_int = 0x00;
pub const IEEE80211_FC0_TYPE_MASK: c_int = 0x0c;
pub const IEEE80211_FC0_TYPE_SHIFT: c_int = 2;
pub const IEEE80211_FC0_TYPE_MGT: c_int = 0x00;
pub const IEEE80211_FC0_TYPE_CTL: c_int = 0x04;
pub const IEEE80211_FC0_TYPE_DATA: c_int = 0x08;

pub const IEEE80211_FC0_SUBTYPE_MASK: c_int = 0xf0;
pub const IEEE80211_FC0_SUBTYPE_SHIFT: c_int = 4;
// For TYPE_MGT
pub const IEEE80211_FC0_SUBTYPE_ASSOC_REQ: c_int = 0x00;
pub const IEEE80211_FC0_SUBTYPE_ASSOC_RESP: c_int = 0x10;
pub const IEEE80211_FC0_SUBTYPE_REASSOC_REQ: c_int = 0x20;
pub const IEEE80211_FC0_SUBTYPE_REASSOC_RESP: c_int = 0x30;
pub const IEEE80211_FC0_SUBTYPE_PROBE_REQ: c_int = 0x40;
pub const IEEE80211_FC0_SUBTYPE_PROBE_RESP: c_int = 0x50;
pub const IEEE80211_FC0_SUBTYPE_BEACON: c_int = 0x80;
pub const IEEE80211_FC0_SUBTYPE_ATIM: c_int = 0x90;
pub const IEEE80211_FC0_SUBTYPE_DISASSOC: c_int = 0xa0;
pub const IEEE80211_FC0_SUBTYPE_AUTH: c_int = 0xb0;
pub const IEEE80211_FC0_SUBTYPE_DEAUTH: c_int = 0xc0;
pub const IEEE80211_FC0_SUBTYPE_ACTION: c_int = 0xd0;
pub const IEEE80211_FC0_SUBTYPE_ACTION_NOACK: c_int = 0xe0;
// For TYPE_CTL
pub const IEEE80211_FC0_SUBTYPE_WRAPPER: c_int = 0x70;
pub const IEEE80211_FC0_SUBTYPE_BAR: c_int = 0x80;
pub const IEEE80211_FC0_SUBTYPE_BA: c_int = 0x90;
pub const IEEE80211_FC0_SUBTYPE_PS_POLL: c_int = 0xa0;
pub const IEEE80211_FC0_SUBTYPE_RTS: c_int = 0xb0;
pub const IEEE80211_FC0_SUBTYPE_CTS: c_int = 0xc0;
pub const IEEE80211_FC0_SUBTYPE_ACK: c_int = 0xd0;
pub const IEEE80211_FC0_SUBTYPE_CF_END: c_int = 0xe0;
pub const IEEE80211_FC0_SUBTYPE_CF_END_ACK: c_int = 0xf0;
// For TYPE_DATA (bit combination)
pub const IEEE80211_FC0_SUBTYPE_DATA: c_int = 0x00;
pub const IEEE80211_FC0_SUBTYPE_DATA_CF_ACK: c_int = 0x10;
pub const IEEE80211_FC0_SUBTYPE_DATA_CF_POLL: c_int = 0x20;
pub const IEEE80211_FC0_SUBTYPE_DATA_CF_ACKPOLL: c_int = 0x30;
pub const IEEE80211_FC0_SUBTYPE_NODATA: c_int = 0x40;
pub const IEEE80211_FC0_SUBTYPE_NODATA_CF_ACK: c_int = 0x50;
pub const IEEE80211_FC0_SUBTYPE_NODATA_CF_POLL: c_int = 0x60;
pub const IEEE80211_FC0_SUBTYPE_NODATA_CF_ACKPOLL: c_int = 0x70;
pub const IEEE80211_FC0_SUBTYPE_QOS: c_int = 0x80;

pub const IEEE80211_FC1_DIR_MASK: c_int = 0x03;
pub const IEEE80211_FC1_DIR_NODS: c_int = 0x00;
pub const IEEE80211_FC1_DIR_TODS: c_int = 0x01;
pub const IEEE80211_FC1_DIR_FROMDS: c_int = 0x02;
pub const IEEE80211_FC1_DIR_DSTODS: c_int = 0x03;

pub const IEEE80211_FC1_MORE_FRAG: c_int = 0x04;
pub const IEEE80211_FC1_RETRY: c_int = 0x08;
pub const IEEE80211_FC1_PWR_MGT: c_int = 0x10;
pub const IEEE80211_FC1_MORE_DATA: c_int = 0x20;
pub const IEEE80211_FC1_PROTECTED: c_int = 0x40;
pub const IEEE80211_FC1_WEP: c_int = 0x40;
pub const IEEE80211_FC1_ORDER: c_int = 0x80;

pub const IEEE80211_SEQ_FRAG_MASK: c_int = 0x000f;
pub const IEEE80211_SEQ_FRAG_SHIFT: c_int = 0;
pub const IEEE80211_SEQ_SEQ_MASK: c_int = 0xfff0;
pub const IEEE80211_SEQ_SEQ_SHIFT: c_int = 4;

pub const IEEE80211_NWID_LEN: c_int = 32;
pub const IEEE80211_MMIE_LEN: c_int = 18;

pub const IEEE80211_QOS_TXOP: c_int = 0xff00;
pub const IEEE80211_QOS_AMSDU: c_int = 0x0080;
pub const IEEE80211_QOS_ACK_POLICY_NORMAL: c_int = 0x0000;
pub const IEEE80211_QOS_ACK_POLICY_NOACK: c_int = 0x0020;
pub const IEEE80211_QOS_ACK_POLICY_NOEXPLACK: c_int = 0x0040;
pub const IEEE80211_QOS_ACK_POLICY_BA: c_int = 0x0060;
pub const IEEE80211_QOS_ACK_POLICY_MASK: c_int = 0x0060;
pub const IEEE80211_QOS_ACK_POLICY_SHIFT: c_int = 5;
pub const IEEE80211_QOS_EOSP: c_int = 0x0010;
pub const IEEE80211_QOS_TID: c_int = 0x000f;

pub const IEEE80211_WMM_IE_AP_QOSINFO_UAPSD: c_int = 0x80;

pub const IEEE80211_WMM_IE_STA_QOSINFO_AC_VO: c_int = 0x01;
pub const IEEE80211_WMM_IE_STA_QOSINFO_AC_VI: c_int = 0x02;
pub const IEEE80211_WMM_IE_STA_QOSINFO_AC_BK: c_int = 0x04;
pub const IEEE80211_WMM_IE_STA_QOSINFO_AC_BE: c_int = 0x08;
pub const IEEE80211_WMM_IE_STA_QOSINFO_AC_MASK: c_int = 0x0f;

pub const IEEE80211_WMM_IE_STA_QOSINFO_SP_ALL: c_int = 0x00;
pub const IEEE80211_WMM_IE_STA_QOSINFO_SP_2: c_int = 0x01;
pub const IEEE80211_WMM_IE_STA_QOSINFO_SP_4: c_int = 0x02;
pub const IEEE80211_WMM_IE_STA_QOSINFO_SP_6: c_int = 0x03;
pub const IEEE80211_WMM_IE_STA_QOSINFO_SP_MASK: c_int = 0x03;
pub const IEEE80211_WMM_IE_STA_QOSINFO_SP_SHIFT: c_int = 5;

#[repr(C, packed)]
pub struct ieee80211_frame_min {
    pub i_fc: [u8; 2],
    pub i_dur: [u8; 2],
    pub i_addr1: [u8; IEEE80211_ADDR_LEN as usize],
    pub i_addr2: [u8; IEEE80211_ADDR_LEN as usize],
}

#[repr(C, packed)]
pub struct ieee80211_frame_rts {
    pub i_fc: [u8; 2],
    pub i_dur: [u8; 2],
    pub i_ra: [u8; IEEE80211_ADDR_LEN as usize],
    pub i_ta: [u8; IEEE80211_ADDR_LEN as usize],
}

#[repr(C, packed)]
pub struct ieee80211_frame_cts {
    pub i_fc: [u8; 2],
    pub i_dur: [u8; 2],
    pub i_ra: [u8; IEEE80211_ADDR_LEN as usize],
}

#[repr(C, packed)]
pub struct ieee80211_frame_ack {
    pub i_fc: [u8; 2],
    pub i_dur: [u8; 2],
    pub i_ra: [u8; IEEE80211_ADDR_LEN as usize],
}

#[repr(C, packed)]
pub struct ieee80211_frame_pspoll {
    pub i_fc: [u8; 2],
    pub i_aid: [u8; 2],
    pub i_bssid: [u8; IEEE80211_ADDR_LEN as usize],
    pub i_ta: [u8; IEEE80211_ADDR_LEN as usize],
}

#[repr(C, packed)]
pub struct ieee80211_frame_cfend {
    pub i_fc: [u8; 2],
    pub i_dur: [u8; 2],
    pub i_ra: [u8; IEEE80211_ADDR_LEN as usize],
    pub i_bssid: [u8; IEEE80211_ADDR_LEN as usize],
}

pub const IEEE80211_CAPINFO_ESS: c_int = 0x0001;
pub const IEEE80211_CAPINFO_IBSS: c_int = 0x0002;
pub const IEEE80211_CAPINFO_CF_POLLABLE: c_int = 0x0004;
pub const IEEE80211_CAPINFO_CF_POLLREQ: c_int = 0x0008;
pub const IEEE80211_CAPINFO_PRIVACY: c_int = 0x0010;
pub const IEEE80211_CAPINFO_SHORT_PREAMBLE: c_int = 0x0020;
pub const IEEE80211_CAPINFO_PBCC: c_int = 0x0040;
pub const IEEE80211_CAPINFO_CHNL_AGILITY: c_int = 0x0080;
pub const IEEE80211_CAPINFO_SPECTRUM_MGMT: c_int = 0x0100;
pub const IEEE80211_CAPINFO_QOS: c_int = 0x0200;
pub const IEEE80211_CAPINFO_SHORT_SLOTTIME: c_int = 0x0400;
pub const IEEE80211_CAPINFO_APSD: c_int = 0x0800;
pub const IEEE80211_CAPINFO_RADIO_MEASUREMENT: c_int = 0x1000;
pub const IEEE80211_CAPINFO_DSSSOFDM: c_int = 0x2000;
pub const IEEE80211_CAPINFO_DELAYED_B_ACK: c_int = 0x4000;
pub const IEEE80211_CAPINFO_IMMEDIATE_B_ACK: c_int = 0x8000;

pub const IEEE80211_ELEMID_SSID: c_int = 0;
pub const IEEE80211_ELEMID_RATES: c_int = 1;
pub const IEEE80211_ELEMID_FHPARMS: c_int = 2;
pub const IEEE80211_ELEMID_DSPARMS: c_int = 3;
pub const IEEE80211_ELEMID_CFPARMS: c_int = 4;
pub const IEEE80211_ELEMID_TIM: c_int = 5;
pub const IEEE80211_ELEMID_IBSSPARMS: c_int = 6;
pub const IEEE80211_ELEMID_COUNTRY: c_int = 7;
pub const IEEE80211_ELEMID_HOPPING_PARMS: c_int = 8;
pub const IEEE80211_ELEMID_HOPPING_PATTERN: c_int = 9;
pub const IEEE80211_ELEMID_REQUEST: c_int = 10;
pub const IEEE80211_ELEMID_QBSS_LOAD: c_int = 11;
pub const IEEE80211_ELEMID_EDCAPARMS: c_int = 12;
pub const IEEE80211_ELEMID_TSPEC: c_int = 13;
pub const IEEE80211_ELEMID_TCLASS: c_int = 14;
pub const IEEE80211_ELEMID_SCHEDULE: c_int = 15;
pub const IEEE80211_ELEMID_CHALLENGE: c_int = 16;
pub const IEEE80211_ELEMID_POWER_CONSTRAINT: c_int = 32;
pub const IEEE80211_ELEMID_POWER_CAP: c_int = 33;
pub const IEEE80211_ELEMID_TPC_REQUEST: c_int = 34;
pub const IEEE80211_ELEMID_TPC_REPORT: c_int = 35;
pub const IEEE80211_ELEMID_SUPP_CHNLS: c_int = 36;
pub const IEEE80211_ELEMID_CSA: c_int = 37;
pub const IEEE80211_ELEMID_MEASUREMENT_REQUEST: c_int = 38;
pub const IEEE80211_ELEMID_MEASUREMENT_REPORT: c_int = 39;
pub const IEEE80211_ELEMID_QUIET: c_int = 40;
pub const IEEE80211_ELEMID_IBSS_DFS: c_int = 41;
pub const IEEE80211_ELEMID_ERP: c_int = 42;
pub const IEEE80211_ELEMID_TS_DELAY: c_int = 43;
pub const IEEE80211_ELEMID_TCLAS: c_int = 44;
pub const IEEE80211_ELEMID_HTCAPS: c_int = 45;
pub const IEEE80211_ELEMID_QOS_CAP: c_int = 46;
pub const IEEE80211_ELEMID_RSN: c_int = 48;
pub const IEEE80211_ELEMID_XRATES: c_int = 50;
pub const IEEE80211_ELEMID_AP_CHNL_REPORT: c_int = 51;
pub const IEEE80211_ELEMID_NBR_REPORT: c_int = 52;
pub const IEEE80211_ELEMID_RCPI: c_int = 53;
pub const IEEE80211_ELEMID_MDE: c_int = 54;
pub const IEEE80211_ELEMID_FTE: c_int = 55;
pub const IEEE80211_ELEMID_TIE: c_int = 56;
pub const IEEE80211_ELEMID_RDE: c_int = 57;
pub const IEEE80211_ELEMID_DSE: c_int = 58;
pub const IEEE80211_ELEMID_SUPP_OPCLASS: c_int = 59;
pub const IEEE80211_ELEMID_XCSA: c_int = 60;
pub const IEEE80211_ELEMID_HTOP: c_int = 61;
pub const IEEE80211_ELEMID_SECONDARY_CHANL_OFFSET: c_int = 62;
pub const IEEE80211_ELEMID_AVG_ACCESS_DELAY: c_int = 63;
pub const IEEE80211_ELEMID_ANTENNA: c_int = 64;
pub const IEEE80211_ELEMID_RSNI: c_int = 65;
pub const IEEE80211_ELEMID_MEASUREMENT_PILOT_TX: c_int = 66;
pub const IEEE80211_ELEMID_AVAIL_CAPACITY: c_int = 67;
pub const IEEE80211_ELEMID_AC_ACCESS_DELAY: c_int = 68;
pub const IEEE80211_ELEMID_TIME_ADVERT: c_int = 69;
pub const IEEE80211_ELEMID_RM: c_int = 70;
pub const IEEE80211_ELEMID_MULTI_BSSID: c_int = 71;
pub const IEEE80211_ELEMID_20_40_CBW_COEX: c_int = 72;
pub const IEEE80211_ELEMID_20_40_CBW_INTOLERANT: c_int = 73;
pub const IEEE80211_ELEMID_SCAN_PARAM_OVERLAP: c_int = 74;
pub const IEEE80211_ELEMID_RIC: c_int = 75;
pub const IEEE80211_ELEMID_MMIE: c_int = 76;
pub const IEEE80211_ELEMID_EVENT_REQUEST: c_int = 78;
pub const IEEE80211_ELEMID_EVENT_REPORT: c_int = 79;
pub const IEEE80211_ELEMID_DIAG_REQUEST: c_int = 80;
pub const IEEE80211_ELEMID_DIAG_REPORT: c_int = 81;
pub const IEEE80211_ELEMID_LOCATION_PARMS: c_int = 82;
pub const IEEE80211_ELEMID_NONTX_BSSID: c_int = 83;
pub const IEEE80211_ELEMID_SSID_LIST: c_int = 84;
pub const IEEE80211_ELEMID_MULTI_BSSID_IDX: c_int = 85;
pub const IEEE80211_ELEMID_FMS_DESC: c_int = 86;
pub const IEEE80211_ELEMID_FMS_REQUEST: c_int = 87;
pub const IEEE80211_ELEMID_FMS_RESPONSE: c_int = 88;
pub const IEEE80211_ELEMID_QOS_TRAFFIC_CAP: c_int = 89;
pub const IEEE80211_ELEMID_MAX_IDLE_PERIOD: c_int = 90;
pub const IEEE80211_ELEMID_TFS_REQUEST: c_int = 91;
pub const IEEE80211_ELEMID_TFS_RESPONSE: c_int = 92;
pub const IEEE80211_ELEMID_WNM_SLEEP: c_int = 93;
pub const IEEE80211_ELEMID_TIM_BCAST_REQUEST: c_int = 94;
pub const IEEE80211_ELEMID_TIM_BCAST_RESPONSE: c_int = 95;
pub const IEEE80211_ELEMID_INTERFERENCE_REPORT: c_int = 96;
pub const IEEE80211_ELEMID_CHNL_USAGE: c_int = 97;
pub const IEEE80211_ELEMID_TIME_ZONE: c_int = 98;
pub const IEEE80211_ELEMID_DMS_REQUEST: c_int = 99;
pub const IEEE80211_ELEMID_DMS_RESPONSE: c_int = 100;
pub const IEEE80211_ELEMID_LINK_ID: c_int = 101;
pub const IEEE80211_ELEMID_WAKE_SCHED: c_int = 102;
pub const IEEE80211_ELEMID_CHNL_SWITCH_TIMING: c_int = 104;
pub const IEEE80211_ELEMID_PTI_CTRL: c_int = 105;
pub const IEEE80211_ELEMID_TPU_BUF_STATUS: c_int = 106;
pub const IEEE80211_ELEMID_INTERWORKING: c_int = 107;
pub const IEEE80211_ELEMID_ADVERT_PROTOCOL: c_int = 108;
pub const IEEE80211_ELEMID_EXPEDITED_BW_REQUEST: c_int = 109;
pub const IEEE80211_ELEMID_QOS_MAP_SET: c_int = 110;
pub const IEEE80211_ELEMID_ROAMING_CONSORTIUM: c_int = 111;
pub const IEEE80211_ELEMID_EMERGENCY_ALERT_ID: c_int = 112;
pub const IEEE80211_ELEMID_MESHCONF: c_int = 113;
pub const IEEE80211_ELEMID_MESHID: c_int = 114;
pub const IEEE80211_ELEMID_MESHLINK: c_int = 115;
pub const IEEE80211_ELEMID_MESHCNGST: c_int = 116;
pub const IEEE80211_ELEMID_MESHPEER: c_int = 117;
pub const IEEE80211_ELEMID_MESHCSA: c_int = 118;
pub const IEEE80211_ELEMID_MESHAWAKEW: c_int = 119;
pub const IEEE80211_ELEMID_MESHBEACONT: c_int = 120;
pub const IEEE80211_ELEMID_MCCAOP_SETUP_REQUEST: c_int = 121;
pub const IEEE80211_ELEMID_MCCAOP_SETUP_REPLY: c_int = 122;
pub const IEEE80211_ELEMID_MCCAOP_ADVERT: c_int = 123;
pub const IEEE80211_ELEMID_MCCAOP_TEARDOWN: c_int = 124;
pub const IEEE80211_ELEMID_MESHGANN: c_int = 125;
pub const IEEE80211_ELEMID_MESHRANN: c_int = 126;
pub const IEEE80211_ELEMID_XCAPS: c_int = 127;
pub const IEEE80211_ELEMID_MESHPREQ: c_int = 130;
pub const IEEE80211_ELEMID_MESHPREP: c_int = 131;
pub const IEEE80211_ELEMID_MESHPERR: c_int = 132;
pub const IEEE80211_ELEMID_MESHPXU: c_int = 137;
pub const IEEE80211_ELEMID_MESHPXUC: c_int = 138;
pub const IEEE80211_ELEMID_AUTH_MESH_PEERING_XCHG: c_int = 139;
pub const IEEE80211_ELEMID_MIC: c_int = 140;
pub const IEEE80211_ELEMID_DEST_URI: c_int = 141;
pub const IEEE80211_ELEMID_U_APSD_COEX: c_int = 142;
pub const IEEE80211_ELEMID_MCCAOP_ADVERT_OVIEW: c_int = 174;
pub const IEEE80211_ELEMID_VHTCAPS: c_int = 191;
pub const IEEE80211_ELEMID_VHTOP: c_int = 192;
pub const IEEE80211_ELEMID_EXT_BSS_LOAD: c_int = 193;
pub const IEEE80211_ELEMID_WIDEBAND_CHNL_SWITCH: c_int = 194;
pub const IEEE80211_ELEMID_VHT_TXPOWER: c_int = 195;
pub const IEEE80211_ELEMID_CHNL_SWITCH_WRAPPER: c_int = 196;
pub const IEEE80211_ELEMID_AID: c_int = 197;
pub const IEEE80211_ELEMID_QUIET_CHNL: c_int = 198;
pub const IEEE80211_ELEMID_OPMODE_NOTIF: c_int = 199;
pub const IEEE80211_ELEMID_VENDOR: c_int = 221;
pub const IEEE80211_ELEMID_EXTENSION: c_int = 255;

pub const IEEE80211_ELEMID_EXT_HECAPS: c_int = 35;
pub const IEEE80211_ELEMID_EXT_HEOP: c_int = 36;

pub const IEEE80211_CATEG_SPECTRUM: c_int = 0;
pub const IEEE80211_CATEG_QOS: c_int = 1;
pub const IEEE80211_CATEG_DLS: c_int = 2;
pub const IEEE80211_CATEG_BA: c_int = 3;
pub const IEEE80211_CATEG_PUB: c_int = 4;
pub const IEEE80211_CATEG_RADIO_MSRMNT: c_int = 5;
pub const IEEE80211_CATEG_FAST_BSS_TRANS: c_int = 6;
pub const IEEE80211_CATEG_HT: c_int = 7;
pub const IEEE80211_CATEG_SA_QUERY: c_int = 8;
pub const IEEE80211_CATEG_PROT_DUAL_PUBLIC_ACTION: c_int = 9;
pub const IEEE80211_CATEG_WNM: c_int = 10;
pub const IEEE80211_CATEG_UNPROT_WNM: c_int = 11;
pub const IEEE80211_CATEG_TDLS: c_int = 12;
pub const IEEE80211_CATEG_MESH: c_int = 13;
pub const IEEE80211_CATEG_MULTIHOP: c_int = 14;
pub const IEEE80211_CATEG_SELF_PROT: c_int = 15;
pub const IEEE80211_CATEG_PROT_VENDOR: c_int = 126;
pub const IEEE80211_CATEG_VENDOR: c_int = 127;

pub const IEEE80211_ACTION_ADDBA_REQ: c_int = 0;
pub const IEEE80211_ACTION_ADDBA_RESP: c_int = 1;
pub const IEEE80211_ACTION_DELBA: c_int = 2;

pub const IEEE80211_ACTION_SA_QUERY_REQ: c_int = 0;
pub const IEEE80211_ACTION_SA_QUERY_RESP: c_int = 1;

pub const IEEE80211_ACTION_NOTIFYCW: c_int = 0;
pub const IEEE80211_ACTION_SM_PWRSAVE: c_int = 1;
pub const IEEE80211_ACTION_PSMP: c_int = 2;
pub const IEEE80211_ACTION_SET_PCO_PHASE: c_int = 3;
pub const IEEE80211_ACTION_CSI: c_int = 4;
pub const IEEE80211_ACTION_NONCOMPRESSED_BF: c_int = 5;
pub const IEEE80211_ACTION_COMPRESSED_BF: c_int = 6;
pub const IEEE80211_ACTION_ASEL_IDX_FEEDBACK: c_int = 7;

pub const IEEE80211_RATE_BASIC: c_int = 0x80;
pub const IEEE80211_RATE_VAL: c_int = 0x7f;
pub const IEEE80211_RATE_SIZE: c_int = 8;
pub const IEEE80211_RATE_MAXSIZE: c_int = 15;

pub const IEEE80211_HT_NUM_MCS: c_int = 77;
pub const IEEE80211_VHT_NUM_MCS: c_int = 10;
pub const IEEE80211_HE_NUM_MCS: c_int = 12;

pub const IEEE80211_BA_ACK_POLICY: c_int = 0x0001;
pub const IEEE80211_BA_MULTI_TID: c_int = 0x0002;
pub const IEEE80211_BA_COMPRESSED: c_int = 0x0004;
pub const IEEE80211_BA_TID_INFO_MASK: c_int = 0xf000;
pub const IEEE80211_BA_TID_INFO_SHIFT: c_int = 12;

pub const IEEE80211_ADDBA_AMSDU: c_int = 0x0001;
pub const IEEE80211_ADDBA_BA_POLICY: c_int = 0x0002;
pub const IEEE80211_ADDBA_TID_MASK: c_int = 0x003c;
pub const IEEE80211_ADDBA_TID_SHIFT: c_int = 2;
pub const IEEE80211_ADDBA_BUFSZ_MASK: c_int = 0xffc0;
pub const IEEE80211_ADDBA_BUFSZ_SHIFT: c_int = 6;

pub const IEEE80211_DELBA_INITIATOR: c_int = 0x0800;
pub const IEEE80211_DELBA_TID_INFO_MASK: c_int = 0xf000;
pub const IEEE80211_DELBA_TID_INFO_SHIFT: c_int = 12;

pub const IEEE80211_ERP_NON_ERP_PRESENT: c_int = 0x01;
pub const IEEE80211_ERP_USE_PROTECTION: c_int = 0x02;
pub const IEEE80211_ERP_BARKER_MODE: c_int = 0x04;

pub const IEEE80211_RSNCAP_PREAUTH: c_int = 0x0001;
pub const IEEE80211_RSNCAP_NOPAIRWISE: c_int = 0x0002;
pub const IEEE80211_RSNCAP_PTKSA_RCNT_MASK: c_int = 0x000c;
pub const IEEE80211_RSNCAP_PTKSA_RCNT_SHIFT: c_int = 2;
pub const IEEE80211_RSNCAP_GTKSA_RCNT_MASK: c_int = 0x0030;
pub const IEEE80211_RSNCAP_GTKSA_RCNT_SHIFT: c_int = 4;
pub const IEEE80211_RSNCAP_RCNT1: c_int = 0;
pub const IEEE80211_RSNCAP_RCNT2: c_int = 1;
pub const IEEE80211_RSNCAP_RCNT4: c_int = 2;
pub const IEEE80211_RSNCAP_RCNT16: c_int = 3;
pub const IEEE80211_RSNCAP_MFPR: c_int = 0x0040;
pub const IEEE80211_RSNCAP_MFPC: c_int = 0x0080;
pub const IEEE80211_RSNCAP_PEERKEYENA: c_int = 0x0200;
pub const IEEE80211_RSNCAP_SPPAMSDUC: c_int = 0x0400;
pub const IEEE80211_RSNCAP_SPPAMSDUR: c_int = 0x0800;
pub const IEEE80211_RSNCAP_PBAC: c_int = 0x1000;
pub const IEEE80211_RSNCAP_EXTENDED_KEYID: c_int = 0x2000;

pub const IEEE80211_HTCAP_LDPC: c_int = 0x00000001;
pub const IEEE80211_HTCAP_CBW20_40: c_int = 0x00000002;
pub const IEEE80211_HTCAP_SMPS_MASK: c_int = 0x0000000c;
pub const IEEE80211_HTCAP_SMPS_SHIFT: c_int = 2;
pub const IEEE80211_HTCAP_SMPS_STA: c_int = 0;
pub const IEEE80211_HTCAP_SMPS_DYN: c_int = 1;
pub const IEEE80211_HTCAP_SMPS_DIS: c_int = 3;
pub const IEEE80211_HTCAP_GF: c_int = 0x00000010;
pub const IEEE80211_HTCAP_SGI20: c_int = 0x00000020;
pub const IEEE80211_HTCAP_SGI40: c_int = 0x00000040;
pub const IEEE80211_HTCAP_TXSTBC: c_int = 0x00000080;
pub const IEEE80211_HTCAP_RXSTBC_MASK: c_int = 0x00000300;
pub const IEEE80211_HTCAP_RXSTBC_SHIFT: c_int = 8;
pub const IEEE80211_HTCAP_DELAYEDBA: c_int = 0x00000400;
pub const IEEE80211_HTCAP_AMSDU7935: c_int = 0x00000800;
pub const IEEE80211_HTCAP_DSSSCCK40: c_int = 0x00001000;
pub const IEEE80211_HTCAP_PSMP: c_int = 0x00002000;
pub const IEEE80211_HTCAP_40INTOLERANT: c_int = 0x00004000;
pub const IEEE80211_HTCAP_LSIGTXOPPROT: c_int = 0x00008000;

pub const IEEE80211_AMPDU_PARAM_LE: c_int = 0x03;
pub const IEEE80211_AMPDU_PARAM_SS: c_int = 0x1c;
pub const IEEE80211_AMPDU_PARAM_SS_NONE: c_int = 0 << 2;
pub const IEEE80211_AMPDU_PARAM_SS_0_25: c_int = 1 << 2;
pub const IEEE80211_AMPDU_PARAM_SS_0_5: c_int = 2 << 2;
pub const IEEE80211_AMPDU_PARAM_SS_1: c_int = 3 << 2;
pub const IEEE80211_AMPDU_PARAM_SS_2: c_int = 4 << 2;
pub const IEEE80211_AMPDU_PARAM_SS_4: c_int = 5 << 2;
pub const IEEE80211_AMPDU_PARAM_SS_8: c_int = 6 << 2;
pub const IEEE80211_AMPDU_PARAM_SS_16: c_int = 7 << 2;

pub const IEEE80211_MCS_RX_RATE_HIGH: c_int = 0x03ff;

pub const IEEE80211_TX_MCS_SET_DEFINED: c_int = 0x01;
pub const IEEE80211_TX_RX_MCS_NOT_EQUAL: c_int = 0x02;
pub const IEEE80211_TX_SPATIAL_STREAMS: c_int = 0x0c;
pub const IEEE80211_TX_UNEQUAL_MODULATION: c_int = 0x10;

pub const IEEE80211_HTXCAP_PCO: c_int = 0x0001;
pub const IEEE80211_HTXCAP_PCOTT_MASK: c_int = 0x0006;
pub const IEEE80211_HTXCAP_PCOTT_SHIFT: c_int = 1;
pub const IEEE80211_HTXCAP_PCOTT_400: c_int = 1;
pub const IEEE80211_HTXCAP_PCOTT_1500: c_int = 2;
pub const IEEE80211_HTXCAP_PCOTT_5000: c_int = 3;
pub const IEEE80211_HTXCAP_MFB_MASK: c_int = 0x0300;
pub const IEEE80211_HTXCAP_MFB_SHIFT: c_int = 8;
pub const IEEE80211_HTXCAP_MFB_NONE: c_int = 0;
pub const IEEE80211_HTXCAP_MFB_UNSOL: c_int = 2;
pub const IEEE80211_HTXCAP_MFB_BOTH: c_int = 3;
pub const IEEE80211_HTXCAP_HTC: c_int = 0x0400;
pub const IEEE80211_HTXCAP_RDRESP: c_int = 0x0800;

pub const IEEE80211_TXBFCAP_IMPLICIT_RX: c_int = 0x00000001;
pub const IEEE80211_TXBFCAP_RSSC: c_int = 0x00000002;
pub const IEEE80211_TXBFCAP_TSSC: c_int = 0x00000004;
pub const IEEE80211_TXBFCAP_RNDP: c_int = 0x00000008;
pub const IEEE80211_TXBFCAP_TNDP: c_int = 0x00000010;
pub const IEEE80211_TXBFCAP_IMPLICIT_TX: c_int = 0x00000020;
pub const IEEE80211_TXBFCAP_CALIB_MASK: c_int = 0x000000c0;
pub const IEEE80211_TXBFCAP_CALIB_SHIFT: c_int = 6;
pub const IEEE80211_TXBFCAP_TX_CSI: c_int = 0x00000100;
pub const IEEE80211_TXBFCAP_EXPLICIT_NSC: c_int = 0x00000200;
pub const IEEE80211_TXBFCAP_EXPLICIT_CSC: c_int = 0x00000400;
pub const IEEE80211_TXBFCAP_CSI_FB_DELAYED: c_int = 0x00000800;
pub const IEEE80211_TXBFCAP_CSI_FB_IMMEDIATE: c_int = 0x00001000;
pub const IEEE80211_TXBFCAP_EXPLICIT_NB_FB_DELAYED: c_int = 0x00002000;
pub const IEEE80211_TXBFCAP_EXPLICIT_NB_FB_IMMEDIATE: c_int = 0x00004000;
pub const IEEE80211_TXBFCAP_EXPLICIT_CB_FB_DELAYED: c_int = 0x00008000;
pub const IEEE80211_TXBFCAP_EXPLICIT_CB_FB_IMMEDIATE: c_int = 0x00010000;
pub const IEEE80211_TXBFCAP_MINIMAL_GROUPING_1_2: c_int = 0x00020000;
pub const IEEE80211_TXBFCAP_MINIMAL_GROUPING_1_4: c_int = 0x00040000;
pub const IEEE80211_TXBFCAP_CSI_NUM_ANT_MASK: c_int = 0x00180000;
pub const IEEE80211_TXBFCAP_CSI_NUM_ANT_SHIFT: c_int = 19;
pub const IEEE80211_TXBFCAP_NS_NUM_ANT_MASK: c_int = 0x00600000;
pub const IEEE80211_TXBFCAP_NS_NUM_ANT_SHIFT: c_int = 21;
pub const IEEE80211_TXBFCAP_CS_NUM_ANT_MASK: c_int = 0x01800000;
pub const IEEE80211_TXBFCAP_CS_NUM_ANT_SHIFT: c_int = 23;
pub const IEEE80211_TXBFCAP_CSI_NUM_ROWS_MASK: c_int = 0x06000000;
pub const IEEE80211_TXBFCAP_CSI_NUM_ROWS_SHIFT: c_int = 25;
pub const IEEE80211_TXBFCAP_CHANL_ESTIMATE_MASK: c_int = 0x18000000;
pub const IEEE80211_TXBFCAP_CHANL_ESTIMATE_SHIFT: c_int = 27;

pub const IEEE80211_ASELCAP_ASEL: c_int = 0x01;
pub const IEEE80211_ASELCAP_CSIFB_TX: c_int = 0x02;
pub const IEEE80211_ASELCAP_ANT_IDX_FB_TX: c_int = 0x04;
pub const IEEE80211_ASELCAP_CSIFB: c_int = 0x08;
pub const IEEE80211_ASELCAP_ANT_IDX_FB: c_int = 0x10;
pub const IEEE80211_ASELCAP_ASEL_RX: c_int = 0x20;
pub const IEEE80211_ASELCAP_TX_SOUND_PPDU: c_int = 0x40;

pub const IEEE80211_HTOP0_SCO_MASK: c_int = 0x03;
pub const IEEE80211_HTOP0_SCO_SHIFT: c_int = 0;
pub const IEEE80211_HTOP0_SCO_SCN: c_int = 0;
pub const IEEE80211_HTOP0_SCO_SCA: c_int = 1;
pub const IEEE80211_HTOP0_SCO_SCB: c_int = 3;
pub const IEEE80211_HTOP0_CHW: c_int = 0x04;
pub const IEEE80211_HTOP0_RIFS: c_int = 0x08;

pub const IEEE80211_HTOP1_PROT_MASK: c_int = 0x0003;
pub const IEEE80211_HTOP1_PROT_SHIFT: c_int = 0;
pub const IEEE80211_HTOP1_NONGF_STA: c_int = 0x0004;

pub const IEEE80211_HTOP1_OBSS_NONHT_STA: c_int = 0x0010;
pub const IEEE80211_HTOP1_CCFS2_SHIFT: c_int = 5;
pub const IEEE80211_HTOP1_CCFS2_MASK: c_int = 0x1fe0;

pub const IEEE80211_HTOP2_DUALBEACON: c_int = 0x0040;
pub const IEEE80211_HTOP2_DUALCTSPROT: c_int = 0x0080;
pub const IEEE80211_HTOP2_STBCBEACON: c_int = 0x0100;
pub const IEEE80211_HTOP2_LSIGTXOP: c_int = 0x0200;
pub const IEEE80211_HTOP2_PCOACTIVE: c_int = 0x0400;
pub const IEEE80211_HTOP2_PCOPHASE40: c_int = 0x0800;

pub const IEEE80211_VHTCAP_MAX_MPDU_LENGTH_MASK: c_uint = 0x00000003;
pub const IEEE80211_VHTCAP_MAX_MPDU_LENGTH_SHIFT: c_uint = 0;
pub const IEEE80211_VHTCAP_MAX_MPDU_LENGTH_3895: c_uint = 0;
pub const IEEE80211_VHTCAP_MAX_MPDU_LENGTH_7991: c_uint = 1;
pub const IEEE80211_VHTCAP_MAX_MPDU_LENGTH_11454: c_uint = 2;
pub const IEEE80211_VHTCAP_CHAN_WIDTH_MASK_: c_uint = 0x0c;
pub const IEEE80211_VHTCAP_CHAN_WIDTH_SHIFT: c_uint = 2;
pub const IEEE80211_VHTCAP_CHAN_WIDTH_80: c_uint = 0;
pub const IEEE80211_VHTCAP_CHAN_WIDTH_160: c_uint = 1;
pub const IEEE80211_VHTCAP_CHAN_WIDTH_160_8080: c_uint = 2;
pub const IEEE80211_VHTCAP_RX_LDPC: c_uint = 0x00000010;
pub const IEEE80211_VHTCAP_SGI80: c_uint = 0x00000020;
pub const IEEE80211_VHTCAP_SGI160: c_uint = 0x00000040;
pub const IEEE80211_VHTCAP_TX_STBC: c_uint = 0x00000080;
pub const IEEE80211_VHTCAP_RX_STBC_SS_MASK: c_uint = 0x00000700;
pub const IEEE80211_VHTCAP_RX_STBC_SS_SHIFT: c_uint = 8;
pub const IEEE80211_VHTCAP_SU_BEAMFORMER: c_uint = 0x00000800;
pub const IEEE80211_VHTCAP_SU_BEAMFORMEE: c_uint = 0x00001000;
pub const IEEE80211_VHTCAP_BEAMFORMEE_STS_MASK: c_uint = 0x0000e000;
pub const IEEE80211_VHTCAP_BEAMFORMEE_STS_SHIFT: c_uint = 13;
pub const IEEE80211_VHTCAP_NUM_STS_MASK: c_uint = 0x00070000;
pub const IEEE80211_VHTCAP_NUM_STS_SHIFT: c_uint = 16;
pub const IEEE80211_VHTCAP_MU_BEAMFORMER: c_uint = 0x00080000;
pub const IEEE80211_VHTCAP_MU_BEAMFORMEE: c_uint = 0x00100000;
pub const IEEE80211_VHTCAP_TXOP_PS: c_uint = 0x00200000;
pub const IEEE80211_VHTCAP_HTC_VHT: c_uint = 0x00400000;
pub const IEEE80211_VHTCAP_MAX_AMPDU_LEN_MASK: c_uint = 0x03800000;
pub const IEEE80211_VHTCAP_MAX_AMPDU_LEN_SHIFT: c_uint = 23;
pub const IEEE80211_VHTCAP_MAX_AMPDU_LEN_8K: c_uint = 0;
pub const IEEE80211_VHTCAP_MAX_AMPDU_LEN_16K: c_uint = 1;
pub const IEEE80211_VHTCAP_MAX_AMPDU_LEN_32K: c_uint = 2;
pub const IEEE80211_VHTCAP_MAX_AMPDU_LEN_64K: c_uint = 3;
pub const IEEE80211_VHTCAP_MAX_AMPDU_LEN_128K: c_uint = 4;
pub const IEEE80211_VHTCAP_MAX_AMPDU_LEN_256K: c_uint = 5;
pub const IEEE80211_VHTCAP_MAX_AMPDU_LEN_512K: c_uint = 6;
pub const IEEE80211_VHTCAP_MAX_AMPDU_LEN_1024K: c_uint = 7;
pub const IEEE80211_VHTCAP_LINK_ADAPT_MASK: c_uint = 0x0c000000;
pub const IEEE80211_VHTCAP_LINK_ADAPT_SHIFT: c_uint = 26;
pub const IEEE80211_VHTCAP_LINK_ADAPT_UNSOL_MFB: c_uint = 2;
pub const IEEE80211_VHTCAP_LINK_ADAPT_MRQ_MFB: c_uint = 3;
pub const IEEE80211_VHTCAP_RX_ANT_PATTERN: c_uint = 0x10000000;
pub const IEEE80211_VHTCAP_TX_ANT_PATTERN: c_uint = 0x20000000;
pub const IEEE80211_VHTCAP_EXT_NSS_BW_SHIFT: c_uint = 30;
pub const IEEE80211_VHTCAP_EXT_NSS_BW_MASK: c_uint = 0xc0000000;

pub const IEEE80211_VHT_MCS_0_7: c_int = 0;
pub const IEEE80211_VHT_MCS_0_8: c_int = 1;
pub const IEEE80211_VHT_MCS_0_9: c_int = 2;
pub const IEEE80211_VHT_MCS_SS_NOT_SUPP: c_int = 3;

pub const IEEE80211_VHT_MAX_LGI_MBIT_S_MASK: c_int = 0x1fff;
pub const IEEE80211_VHT_MAX_LGI_MBIT_S_SHIFT: c_int = 0;
pub const IEEE80211_VHT_EXT_NSS_BW_CAPABLE: c_int = 1 << 13;

pub const IEEE80211_VHT_NUM_SS: c_int = 8;

pub const IEEE80211_VHTOP0_CHAN_WIDTH_MASK: c_int = 0x03;
pub const IEEE80211_VHTOP0_CHAN_WIDTH_SHIFT: c_int = 0;
pub const IEEE80211_VHTOP0_CHAN_WIDTH_HT: c_int = 0;
pub const IEEE80211_VHTOP0_CHAN_WIDTH_80: c_int = 1;
pub const IEEE80211_VHTOP0_CHAN_WIDTH_160: c_int = 2;
pub const IEEE80211_VHTOP0_CHAN_WIDTH_8080: c_int = 3;

pub const IEEE80211_HE_MAC_CAPS_LEN: c_int = 6;
pub const IEEE80211_HE_PHY_CAPS_LEN: c_int = 11;
pub const IEEE80211_HE_CAPS_FIXED_LEN: c_int =
    IEEE80211_HE_MAC_CAPS_LEN + IEEE80211_HE_PHY_CAPS_LEN;

pub const IEEE80211_HE_MCS_NSS_80_LEN: c_int = 4;

pub const IEEE80211_HE_CAPS_MINLEN: c_int =
    1 + IEEE80211_HE_CAPS_FIXED_LEN + IEEE80211_HE_MCS_NSS_80_LEN;

pub const IEEE80211_HE_PHYCAP0_CHAN_WIDTH_40_IN_2G: c_int = 0x02;
pub const IEEE80211_HE_PHYCAP0_CHAN_WIDTH_40_80_IN_5G: c_int = 0x04;
pub const IEEE80211_HE_PHYCAP0_CHAN_WIDTH_160_IN_5G: c_int = 0x08;
pub const IEEE80211_HE_PHYCAP0_CHAN_WIDTH_8080_IN_5G: c_int = 0x10;

pub const IEEE80211_HE_MCS_0_7: c_int = 0;
pub const IEEE80211_HE_MCS_0_9: c_int = 1;
pub const IEEE80211_HE_MCS_0_11: c_int = 2;
pub const IEEE80211_HE_MCS_SS_NOT_SUPP: c_int = 3;

pub const IEEE80211_HE_NUM_SS: c_int = 8;

pub const IEEE80211_HEOP_PARAMS_LEN: c_int = 4;
pub const IEEE80211_HEOP_BASIC_MCS_LEN: c_int = 2;
pub const IEEE80211_HEOP_FIXED_LEN: c_int =
    IEEE80211_HEOP_PARAMS_LEN + IEEE80211_HEOP_BASIC_MCS_LEN;

#[repr(C)]
pub enum ieee80211_edca_ac {
    EDCA_AC_BK = 1,
    EDCA_AC_BE = 0,
    EDCA_AC_VI = 2,
    EDCA_AC_VO = 3,
}

pub const EDCA_NUM_AC: c_int = 4;

pub const IEEE80211_NUM_TID: c_int = 16;

pub const ATHEROS_CAP_TURBO_PRIME: c_int = 0x01;
pub const ATHEROS_CAP_COMPRESSION: c_int = 0x02;
pub const ATHEROS_CAP_FAST_FRAME: c_int = 0x04;
pub const ATHEROS_CAP_BOOST: c_int = 0x80;

pub const ATHEROS_OUI: [u8; 3] = [0x00, 0x03, 0x7f];
pub const BROADCOM_OU: [u8; 3] = [0x00, 0x90, 0x4f];
pub const IEEE80211_OUI: [u8; 3] = [0x00, 0x0f, 0xac];
pub const MICROSOFT_OUI: [u8; 3] = [0x00, 0x50, 0xf2];

pub const IEEE80211_AUTH_ALG_OPEN: c_int = 0x0000;
pub const IEEE80211_AUTH_ALG_SHARED: c_int = 0x0001;
pub const IEEE80211_AUTH_ALG_LEAP: c_int = 0x0080;

pub const IEEE80211_AUTH_OPEN_REQUEST: c_int = 1;
pub const IEEE80211_AUTH_OPEN_RESPONSE: c_int = 2;

pub const IEEE80211_AUTH_SHARED_REQUEST: c_int = 1;
pub const IEEE80211_AUTH_SHARED_CHALLENGE: c_int = 2;
pub const IEEE80211_AUTH_SHARED_RESPONSE: c_int = 3;
pub const IEEE80211_AUTH_SHARED_PASS: c_int = 4;

pub const IEEE80211_REASON_UNSPECIFIED: c_int = 1;
pub const IEEE80211_REASON_AUTH_EXPIRE: c_int = 2;
pub const IEEE80211_REASON_AUTH_LEAVE: c_int = 3;
pub const IEEE80211_REASON_ASSOC_EXPIRE: c_int = 4;
pub const IEEE80211_REASON_ASSOC_TOOMANY: c_int = 5;
pub const IEEE80211_REASON_NOT_AUTHED: c_int = 6;
pub const IEEE80211_REASON_NOT_ASSOCED: c_int = 7;
pub const IEEE80211_REASON_ASSOC_LEAVE: c_int = 8;
pub const IEEE80211_REASON_ASSOC_NOT_AUTHED: c_int = 9;

pub const IEEE80211_REASON_RSN_REQUIRED: c_int = 11;
pub const IEEE80211_REASON_RSN_INCONSISTENT: c_int = 12;
pub const IEEE80211_REASON_IE_INVALID: c_int = 13;
pub const IEEE80211_REASON_MIC_FAILURE: c_int = 14;
pub const IEEE80211_REASON_4WAY_TIMEOUT: c_int = 15;
pub const IEEE80211_REASON_GROUP_TIMEOUT: c_int = 16;
pub const IEEE80211_REASON_RSN_DIFFERENT_IE: c_int = 17;
pub const IEEE80211_REASON_BAD_GROUP_CIPHER: c_int = 18;
pub const IEEE80211_REASON_BAD_PAIRWISE_CIPHER: c_int = 19;
pub const IEEE80211_REASON_BAD_AKMP: c_int = 20;
pub const IEEE80211_REASON_RSN_IE_VER_UNSUP: c_int = 21;
pub const IEEE80211_REASON_RSN_IE_BAD_CAP: c_int = 22;
pub const IEEE80211_REASON_CIPHER_REJ_POLICY: c_int = 24;
pub const IEEE80211_REASON_SETUP_REQUIRED: c_int = 38;
pub const IEEE80211_REASON_TIMEOUT: c_int = 39;

pub const IEEE80211_STATUS_SUCCESS: c_int = 0;
pub const IEEE80211_STATUS_UNSPECIFIED: c_int = 1;
pub const IEEE80211_STATUS_CAPINFO: c_int = 10;
pub const IEEE80211_STATUS_NOT_ASSOCED: c_int = 11;
pub const IEEE80211_STATUS_OTHER: c_int = 12;
pub const IEEE80211_STATUS_ALG: c_int = 13;
pub const IEEE80211_STATUS_SEQUENCE: c_int = 14;
pub const IEEE80211_STATUS_CHALLENGE: c_int = 15;
pub const IEEE80211_STATUS_TIMEOUT: c_int = 16;
pub const IEEE80211_STATUS_TOOMANY: c_int = 17;
pub const IEEE80211_STATUS_BASIC_RATE: c_int = 18;
pub const IEEE80211_STATUS_SP_REQUIRED: c_int = 19;
pub const IEEE80211_STATUS_PBCC_REQUIRED: c_int = 20;
pub const IEEE80211_STATUS_CA_REQUIRED: c_int = 21;
pub const IEEE80211_STATUS_TOO_MANY_STATIONS: c_int = 22;
pub const IEEE80211_STATUS_RATES: c_int = 23;
pub const IEEE80211_STATUS_SHORTSLOT_REQUIRED: c_int = 25;
pub const IEEE80211_STATUS_DSSSOFDM_REQUIRED: c_int = 26;
pub const IEEE80211_STATUS_TRY_AGAIN_LATER: c_int = 30;
pub const IEEE80211_STATUS_MFP_POLICY: c_int = 31;
pub const IEEE80211_STATUS_REFUSED: c_int = 37;
pub const IEEE80211_STATUS_INVALID_PARAM: c_int = 38;
pub const IEEE80211_STATUS_IE_INVALID: c_int = 40;
pub const IEEE80211_STATUS_BAD_GROUP_CIPHER: c_int = 41;
pub const IEEE80211_STATUS_BAD_PAIRWISE_CIPHER: c_int = 42;
pub const IEEE80211_STATUS_BAD_AKMP: c_int = 43;
pub const IEEE80211_STATUS_RSN_IE_VER_UNSUP: c_int = 44;
pub const IEEE80211_STATUS_CIPHER_REJ_POLICY: c_int = 46;

pub const IEEE80211_WEP_KEYLEN: c_int = 5;
pub const IEEE80211_WEP_NKID: c_int = 4;
pub const IEEE80211_CHALLENGE_LEN: c_int = 128;

pub const IEEE80211_WEP_IVLEN: c_int = 3;
pub const IEEE80211_WEP_KIDLEN: c_int = 1;
pub const IEEE80211_WEP_CRCLEN: c_int = 4;
pub const IEEE80211_CRC_LEN: c_int = 4;
pub const IEEE80211_WEP_TOTLEN: c_int =
    IEEE80211_WEP_IVLEN + IEEE80211_WEP_KIDLEN + IEEE80211_WEP_CRCLEN;

pub const IEEE80211_WEP_EXTIV: c_int = 0x20;
pub const IEEE80211_WEP_EXTIVLEN: c_int = 4;
pub const IEEE80211_WEP_MICLEN: c_int = 8;

pub const IEEE80211_MTU_MAX: c_int = 2290;
pub const IEEE80211_MTU_MIN: c_int = 32;

pub const IEEE80211_MAX_LEN: c_int =
    2300 + IEEE80211_CRC_LEN + IEEE80211_WEP_IVLEN + IEEE80211_WEP_KIDLEN + IEEE80211_WEP_CRCLEN;

pub const IEEE80211_ACK_LEN: c_int =
    std::mem::size_of::<ieee80211_frame_ack>() as c_int + IEEE80211_CRC_LEN;
pub const IEEE80211_MIN_LEN: c_int =
    std::mem::size_of::<ieee80211_frame_min>() as c_int + IEEE80211_CRC_LEN;

pub const IEEE80211_AID_MAX: c_int = 2007;
pub const IEEE80211_AID_DEF: c_int = 1800;

pub const IEEE80211_RTS_DEFAULT: c_int = 512;
pub const IEEE80211_RTS_MIN: c_int = 1;
pub const IEEE80211_RTS_MAX: c_int = IEEE80211_MAX_LEN as c_int;

pub const IEEE80211_PLCP_SERVICE: c_int = 0x00;
pub const IEEE80211_PLCP_SERVICE_PBCC: c_int = 0x08;
pub const IEEE80211_PLCP_SERVICE_LENEXT: c_int = 0x80;

pub const IEEE80211_DUR_TU: c_int = 1024;
pub const IEEE80211_DUR_DS_LONG_PREAMBLE: c_int = 144;
pub const IEEE80211_DUR_DS_SHORT_PREAMBLE: c_int = 72;
pub const IEEE80211_DUR_DS_PREAMBLE_DIFFERENCE: c_int =
    IEEE80211_DUR_DS_LONG_PREAMBLE - IEEE80211_DUR_DS_SHORT_PREAMBLE;
pub const IEEE80211_DUR_DS_FAST_PLCPHDR: c_int = 24;
pub const IEEE80211_DUR_DS_SLOW_PLCPHDR: c_int = 48;
pub const IEEE80211_DUR_DS_PLCPHDR_DIFFERENCE: c_int =
    IEEE80211_DUR_DS_SLOW_PLCPHDR - IEEE80211_DUR_DS_FAST_PLCPHDR;
pub const IEEE80211_DUR_DS_SLOW_ACK: c_int = 112;
pub const IEEE80211_DUR_DS_FAST_ACK: c_int = 56;
pub const IEEE80211_DUR_DS_SLOW_CTS: c_int = 112;
pub const IEEE80211_DUR_DS_FAST_CTS: c_int = 56;
pub const IEEE80211_DUR_DS_SLOT: c_int = 20;
pub const IEEE80211_DUR_DS_SHSLOT: c_int = 9;
pub const IEEE80211_DUR_DS_SIFS: c_int = 10;
pub const IEEE80211_DUR_DS_PIFS: c_int = IEEE80211_DUR_DS_SIFS + IEEE80211_DUR_DS_SLOT;
pub const IEEE80211_DUR_DS_DIFS: c_int = IEEE80211_DUR_DS_SIFS + 2 * IEEE80211_DUR_DS_SLOT;
pub const IEEE80211_DUR_DS_EIFS: c_int = IEEE80211_DUR_DS_SIFS
    + IEEE80211_DUR_DS_SLOW_ACK
    + IEEE80211_DUR_DS_LONG_PREAMBLE
    + IEEE80211_DUR_DS_SLOW_PLCPHDR
    + IEEE80211_DUR_DS_DIFS;

pub const EAPOL_KEY_NONCE_LEN: c_int = 32;
pub const EAPOL_KEY_IV_LEN: c_int = 16;
pub const EAPOL_KEY_MIC_LEN: c_int = 16;

pub const EAPOL_VERSION: c_int = 1;
pub const EAP_PACKET: c_int = 0;
pub const EAPOL_START: c_int = 1;
pub const EAPOL_LOGOFF: c_int = 2;
pub const EAPOL_KEY: c_int = 3;
pub const EAPOL_ASF_ALERT: c_int = 4;
pub const EAPOL_KEY_DESC_RC4: c_int = 1;
pub const EAPOL_KEY_DESC_IEEE80211: c_int = 2;
pub const EAPOL_KEY_DESC_WPA: c_int = 254;
pub const EAPOL_KEY_VERSION_MASK: c_int = 0x7;
pub const EAPOL_KEY_DESC_V1: c_int = 1;
pub const EAPOL_KEY_DESC_V2: c_int = 2;
pub const EAPOL_KEY_DESC_V3: c_int = 3;
pub const EAPOL_KEY_PAIRWISE: c_int = 1 << 3;
pub const EAPOL_KEY_INSTALL: c_int = 1 << 6;
pub const EAPOL_KEY_KEYACK: c_int = 1 << 7;
pub const EAPOL_KEY_KEYMIC: c_int = 1 << 8;
pub const EAPOL_KEY_SECURE: c_int = 1 << 9;
pub const EAPOL_KEY_ERROR: c_int = 1 << 10;
pub const EAPOL_KEY_REQUEST: c_int = 1 << 11;
pub const EAPOL_KEY_ENCRYPTED: c_int = 1 << 12;
pub const EAPOL_KEY_SMK: c_int = 1 << 13;
pub const EAPOL_KEY_WPA_KID_MASK: c_int = 0x03;
pub const EAPOL_KEY_WPA_KID_SHIFT: c_int = 4;
pub const EAPOL_KEY_WPA_TX: c_int = EAPOL_KEY_INSTALL;

#[repr(C, packed)]
pub struct ieee80211_eapol_key {
    pub version: u8,
    pub type_: u8,
    pub len: [u8; 2],
    pub desc: u8,
    pub info: [u8; 2],
    pub keylen: [u8; 2],
    pub replaycnt: [u8; 8],
    pub nonce: [u8; EAPOL_KEY_NONCE_LEN as usize],
    pub iv: [u8; EAPOL_KEY_IV_LEN as usize],
    pub rsc: [u8; 8],
    pub reserved: [u8; 8],
    pub mic: [u8; EAPOL_KEY_MIC_LEN as usize],
    pub paylen: [u8; 2],
}

#[repr(C, packed)]
pub struct ieee80211_ptk {
    kck: [u8; 16],
    kek: [u8; 16],
    tk: [u8; 32],
}

pub const IEEE80211_PMKID_LEN: c_int = 16;
pub const IEEE80211_SMKID_LEN: c_int = 16;

pub const IEEE80211_KDE_GTK: c_int = 1;
pub const IEEE80211_KDE_MACADDR: c_int = 3;
pub const IEEE80211_KDE_PMKID: c_int = 4;
pub const IEEE80211_KDE_SMK: c_int = 5;
pub const IEEE80211_KDE_NONCE: c_int = 6;
pub const IEEE80211_KDE_LIFETIME: c_int = 7;
pub const IEEE80211_KDE_ERROR: c_int = 8;
pub const IEEE80211_KDE_IGTK: c_int = 9;

pub enum ieee80211_htprot {
    IEEE80211_HTPROT_NONE = 0,
    IEEE80211_HTPROT_NONMEMBER,
    IEEE80211_HTPROT_20MHZ,
    IEEE80211_HTPROT_NONHT_MIXED,
}
