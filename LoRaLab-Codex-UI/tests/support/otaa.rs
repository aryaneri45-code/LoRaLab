use lrwn::{
    keys, AES128Key, FCtrl, FRMPayload, FType, JoinRequestPayload, MACPayload, MACVersion, Major,
    Payload, PhyPayload, EUI64, FHDR, MHDR,
};

pub(crate) const DEV_EUI: &str = "0102030405060708";
pub(crate) const JOIN_EUI: &str = "1020304050607080";

pub(crate) fn key() -> AES128Key {
    AES128Key::from_bytes([23; 16])
}

pub(crate) fn request(eui: &str, nonce: u16, key: AES128Key) -> Vec<u8> {
    let mut phy = PhyPayload {
        mhdr: MHDR {
            f_type: FType::JoinRequest,
            major: Major::LoRaWANR1,
        },
        payload: Payload::JoinRequest(JoinRequestPayload {
            join_eui: JOIN_EUI.parse().unwrap(),
            dev_eui: eui.parse::<EUI64>().unwrap(),
            dev_nonce: nonce,
        }),
        mic: None,
    };
    phy.set_join_request_mic(&key).unwrap();
    phy.to_vec().unwrap()
}

pub(crate) fn payload(session: u32, nonce: u16, counter: u32, confirmed: bool) -> Vec<u8> {
    payload_with(session, nonce, counter, confirmed, Some((1, &[30, 10])))
}

pub(crate) fn payload_with(
    session: u32,
    nonce: u16,
    counter: u32,
    confirmed: bool,
    data: Option<(u8, &[u8])>,
) -> Vec<u8> {
    let root = key();
    let addr = "00000101".parse().unwrap();
    let join = JOIN_EUI.parse().unwrap();
    let net = "000000".parse().unwrap();
    let nwk = keys::get_f_nwk_s_int_key(false, &root, &net, &join, session, nonce).unwrap();
    let app = keys::get_app_s_key(false, &root, &net, &join, session, nonce).unwrap();
    let mut phy = PhyPayload {
        mhdr: MHDR {
            f_type: if confirmed {
                FType::ConfirmedDataUp
            } else {
                FType::UnconfirmedDataUp
            },
            major: Major::LoRaWANR1,
        },
        payload: Payload::MACPayload(MACPayload {
            fhdr: FHDR {
                devaddr: addr,
                f_ctrl: FCtrl::default(),
                f_cnt: counter,
                f_opts: lrwn::MACCommandSet::new(Vec::new()),
            },
            f_port: data.map(|(port, _)| port),
            frm_payload: data.map(|(_, bytes)| FRMPayload::Raw(bytes.to_vec())),
        }),
        mic: None,
    };
    if let Some((port, _)) = data {
        phy.encrypt_frm_payload(if port == 0 { &nwk } else { &app })
            .unwrap();
    }
    phy.set_uplink_data_mic(MACVersion::LoRaWAN1_0, 0, 0, 0, &nwk, &nwk)
        .unwrap();
    phy.to_vec().unwrap()
}
