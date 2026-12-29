use serde_json::{json, Value};

pub const PARSER_VERSION: &str = "ts001-1.0.4/1";
pub const MTYPES: [&str; 8] = [
    "JoinRequest",
    "JoinAccept",
    "UnconfirmedDataUp",
    "UnconfirmedDataDown",
    "ConfirmedDataUp",
    "ConfirmedDataDown",
    "Reserved",
    "Proprietary",
];

pub struct FrameMetadata {
    pub parser_version: Option<&'static str>,
    pub parse_status: &'static str,
    pub mic_status: &'static str,
    pub reason: Option<&'static str>,
    pub mtype: Option<&'static str>,
    pub major: Option<u8>,
    pub join_eui: Option<String>,
    pub dev_eui: Option<String>,
    pub dev_nonce: Option<u16>,
    pub dev_addr: Option<String>,
    pub fctrl: Option<u8>,
    pub fcnt16: Option<u16>,
    pub fopts_len: Option<u8>,
    pub fport: Option<u8>,
}

impl FrameMetadata {
    pub fn view(&self) -> Value {
        json!({
            "parser_version": self.parser_version, "parse_status": self.parse_status,
            "mic_status": self.mic_status, "reason": self.reason, "mtype": self.mtype,
            "major": self.major, "join_eui": self.join_eui, "dev_eui": self.dev_eui,
            "dev_nonce": self.dev_nonce, "dev_addr": self.dev_addr, "fctrl": self.fctrl,
            "fcnt16": self.fcnt16, "fopts_len": self.fopts_len, "fport": self.fport
        })
    }
}

// PHYPayload is the decoded rxpk data. The final four octets of supported
// frame types are reserved for the MIC. No payload or MIC bytes are returned.
pub fn inspect(bytes: Option<&[u8]>) -> FrameMetadata {
    let mut frame = FrameMetadata {
        parser_version: bytes.map(|_| PARSER_VERSION),
        parse_status: "unavailable",
        mic_status: if bytes.is_some() {
            "not_checked"
        } else {
            "unavailable"
        },
        reason: Some("payload_unavailable"),
        mtype: None,
        major: None,
        join_eui: None,
        dev_eui: None,
        dev_nonce: None,
        dev_addr: None,
        fctrl: None,
        fcnt16: None,
        fopts_len: None,
        fport: None,
    };
    if let Some(bytes) = bytes {
        let result = parse(bytes, &mut frame);
        (frame.parse_status, frame.reason) = match result {
            Ok(()) => ("ok", None),
            Err((status, reason)) => (status, Some(reason)),
        };
    }
    frame
}

fn parse(bytes: &[u8], frame: &mut FrameMetadata) -> Result<(), (&'static str, &'static str)> {
    let Some(&mhdr) = bytes.first() else {
        return Err(("malformed", "empty_payload"));
    };
    let kind = mhdr >> 5;
    let major = mhdr & 0x03;
    frame.mtype = Some(MTYPES[usize::from(kind)]);
    frame.major = Some(major);
    if bytes.len() > 255 {
        return Err(("malformed", "payload_too_long"));
    }
    if matches!(kind, 0 | 2 | 4) && bytes.len() < 5 {
        return Err(("malformed", "truncated_frame"));
    }
    if major != 0 {
        return Err(("unsupported", "unsupported_major"));
    }
    match kind {
        0 => {
            let Ok(join) = <&[u8; 23]>::try_from(bytes) else {
                return Err(("malformed", "invalid_join_length"));
            };
            let join_eui = u64::from_le_bytes(join[1..9].try_into().unwrap());
            let dev_eui = u64::from_le_bytes(join[9..17].try_into().unwrap());
            frame.join_eui = Some(format!("{join_eui:016x}"));
            frame.dev_eui = Some(format!("{dev_eui:016x}"));
            frame.dev_nonce = Some(u16::from_le_bytes([join[17], join[18]]));
        }
        2 | 4 => {
            let mac = &bytes[1..bytes.len() - 4];
            let [a, b, c, d, fctrl, lo, hi, rest @ ..] = mac else {
                return Err(("malformed", "truncated_fhdr"));
            };
            let addr = u32::from_le_bytes([*a, *b, *c, *d]);
            let fopts_len = *fctrl & 0x0f;
            frame.dev_addr = Some(format!("{addr:08x}"));
            frame.fctrl = Some(*fctrl);
            frame.fcnt16 = Some(u16::from_le_bytes([*lo, *hi]));
            frame.fopts_len = Some(fopts_len);
            let Some(after_fopts) = rest.get(usize::from(fopts_len)..) else {
                return Err(("malformed", "truncated_fopts"));
            };
            frame.fport = after_fopts.first().copied();
            if fopts_len > 0 && frame.fport == Some(0) {
                return Err(("malformed", "fport_zero_with_fopts"));
            }
        }
        _ => return Err(("unsupported", "unsupported_mtype")),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    fn fixtures() -> Vec<(String, Vec<u8>, Value)> {
        let cases: Vec<Value> =
            serde_json::from_str(include_str!("../tests/fixtures/lorawan.json")).unwrap();
        cases
            .into_iter()
            .map(|case| {
                let bytes = case["hex"]
                    .as_str()
                    .unwrap()
                    .split_whitespace()
                    .map(|b| u8::from_str_radix(b, 16).unwrap())
                    .collect();
                (
                    case["name"].as_str().unwrap().to_owned(),
                    bytes,
                    case["expected"].clone(),
                )
            })
            .collect()
    }

    #[test]
    fn all_fixture_fields() {
        for (name, bytes, expected) in fixtures() {
            let actual = inspect(Some(&bytes)).view();
            for key in actual.as_object().unwrap().keys() {
                let value = match key.as_str() {
                    "parser_version" => &json!(PARSER_VERSION),
                    "mic_status" => &json!("not_checked"),
                    _ => &expected[key],
                };
                assert_eq!(&actual[key], value, "{name}: {key}");
            }
            for key in expected.as_object().unwrap().keys() {
                assert!(actual.get(key).is_some(), "{name}: {key}");
            }
        }
    }

    #[test]
    fn every_truncated_prefix() {
        for (name, bytes, _) in fixtures() {
            for end in 0..bytes.len() {
                let frame = inspect(Some(&bytes[..end]));
                // Uplink prefixes long enough for another frame can carry an apparent MIC.
                let status = match (name.as_str(), end) {
                    ("unsupported", 1..) => "unsupported",
                    ("unconfirmed", 14..) | ("confirmed", 12..) => "ok",
                    _ => "malformed",
                };
                assert_eq!(frame.parse_status, status, "{name}: {end}");
                assert_eq!(frame.mic_status, "not_checked");
                if status == "ok" {
                    assert_eq!(
                        frame.fport,
                        (end > (12 + usize::from(frame.fopts_len.unwrap())))
                            .then_some(if name == "confirmed" { 0 } else { 1 })
                    );
                }
            }
        }
    }

    #[test]
    fn parser_limits_and_missing_bytes() {
        assert_eq!(inspect(None).parse_status, "unavailable");
        assert_eq!(inspect(None).parser_version, None);
        assert_eq!(inspect(Some(&[0; 256])).reason, Some("payload_too_long"));
        assert_eq!(inspect(Some(&[0x41; 12])).reason, Some("unsupported_major"));
        assert_eq!(inspect(Some(&[0; 24])).reason, Some("invalid_join_length"));
        let mut frame = [0; 255];
        frame[0] = 0x40;
        frame[5] = 15;
        frame[23] = 223;
        let metadata = inspect(Some(&frame));
        assert_eq!(metadata.parse_status, "ok");
        assert_eq!((metadata.fopts_len, metadata.fport), (Some(15), Some(223)));
        frame[23] = 0;
        assert_eq!(inspect(Some(&frame)).reason, Some("fport_zero_with_fopts"));
    }
}
