use lrwn::{
    region::{self, CommonName, Region},
    DevAddr, NetID, EUI64,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    io,
    net::{Ipv4Addr, SocketAddr, SocketAddrV4},
    path::Path,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Monitor,
    LocalTest,
    Radio,
}

impl Mode {
    pub fn parse(s: &str) -> io::Result<Self> {
        match s {
            "monitor" => Ok(Self::Monitor),
            "local-test" => Ok(Self::LocalTest),
            "radio" => Ok(Self::Radio),
            _ => Err(io::Error::other(
                "Mode harus monitor, local-test atau radio",
            )),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Monitor => "monitor",
            Self::LocalTest => "local-test",
            Self::Radio => "radio",
        }
    }
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub id: String,
    pub mac: String,
    pub regional_revision: String,
    pub variant: String,
    pub verification: String,
    pub channels_hz: [u32; 2],
    pub rx1_offset: u8,
    pub rx_delay_s: u8,
    pub rx2_hz: u32,
    pub rx2_dr: u8,
    pub tx_power_dbm: u8,
    pub net_id: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Gateway {
    eui: String,
    ip: Ipv4Addr,
    port: Option<u16>,
    rf_chain: u8,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Device {
    pub dev_eui: String,
    pub join_eui: String,
    pub dev_addr: String,
    pub key_ref: String,
    #[serde(default)]
    pub archived: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
    profile: Profile,
    gateways: Vec<Gateway>,
    devices: Vec<Device>,
}

pub struct NetworkConfig {
    pub mode: Mode,
    pub profile: Profile,
    pub region: Box<dyn Region + Send + Sync>,
    gateways: BTreeMap<String, Gateway>,
    pub devices: BTreeMap<String, Device>,
}

fn invalid(s: &'static str) -> io::Error {
    io::Error::other(s)
}

pub fn identifier(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
}

fn hex(s: &str, size: usize) -> bool {
    s.len() == size && s.bytes().all(|b| b.is_ascii_hexdigit())
}

impl NetworkConfig {
    pub fn load(mode: Mode, udp: SocketAddrV4, path: Option<&Path>) -> io::Result<Option<Self>> {
        if mode == Mode::Monitor {
            return Ok(None);
        }
        let path = path.ok_or_else(|| invalid("Mode aktif memerlukan network-config"))?;
        let input = std::fs::read_to_string(path)
            .map_err(|_| invalid("Berkas konfigurasi jaringan tidak dapat dibaca"))?;
        Self::parse(mode, udp, &input).map(Some)
    }

    pub(super) fn parse(mode: Mode, udp: SocketAddrV4, input: &str) -> io::Result<Self> {
        if udp.port() == 1700
            || (mode == Mode::LocalTest && !udp.ip().is_loopback())
            || (mode == Mode::Radio && !udp.ip().is_private())
        {
            return Err(invalid(
                "Mode aktif memerlukan alamat UDP terisolasi selain port 1700",
            ));
        }
        let Document {
            mut profile,
            gateways,
            devices,
        } = toml::from_str(input).map_err(|_| invalid("Konfigurasi jaringan tidak valid"))?;
        let variant = match profile.variant.as_str() {
            "AS923-1" => CommonName::AS923,
            "AS923-2" => CommonName::AS923_2,
            "AS923-3" => CommonName::AS923_3,
            "AS923-4" => CommonName::AS923_4,
            _ => return Err(invalid("Varian AS923 harus dipilih secara eksplisit")),
        };
        let region = region::get(variant, false, true);
        let defaults = region.get_defaults();
        let channels = [0, 1].map(|i| region.get_uplink_channel(i).unwrap().frequency);
        profile.channels_hz.sort_unstable();
        profile.verification = profile.verification.trim().into();
        profile.net_id.make_ascii_lowercase();
        if !identifier(&profile.id)
            || profile.mac != "1.0.4"
            || profile.regional_revision != "RP002-1.0.4"
            || profile.channels_hz != channels
            || profile.rx1_offset != 0
            || !(1..=15).contains(&profile.rx_delay_s)
            || profile.rx2_hz != defaults.rx2_frequency
            || profile.rx2_dr != defaults.rx2_dr
            || profile.tx_power_dbm > 14
            || profile.verification.len() > 200
            || (mode == Mode::LocalTest && profile.verification != "synthetic")
            || (mode == Mode::Radio
                && (profile.verification.is_empty() || profile.verification == "synthetic"))
            || !matches!(profile.net_id.as_str(), "000000" | "000001")
        {
            return Err(invalid(
                "Parameter profil Class A atau sumber verifikasi tidak valid",
            ));
        }
        let net_id: NetID = profile
            .net_id
            .parse()
            .map_err(|_| invalid("NetID tidak valid"))?;
        let mut gateway_map = BTreeMap::new();
        let mut routes = BTreeSet::new();
        if !(1..=32).contains(&gateways.len()) || !(1..=128).contains(&devices.len()) {
            return Err(invalid(
                "Daftarkan gateway dan perangkat pada konfigurasi jaringan",
            ));
        }
        for mut gateway in gateways {
            gateway.eui.make_ascii_lowercase();
            let allowed = match mode {
                Mode::LocalTest => {
                    gateway.ip.is_loopback()
                        && gateway.port.is_some_and(|p| p != 0 && p != udp.port())
                }
                Mode::Radio => {
                    gateway.ip.is_private() && gateway.ip != *udp.ip() && gateway.port.is_none()
                }
                Mode::Monitor => false,
            };
            if !hex(&gateway.eui, 16)
                || !allowed
                || gateway.rf_chain > 1
                || !routes.insert((gateway.ip, gateway.port))
            {
                return Err(invalid(
                    "Alamat atau identitas gateway jaringan tidak valid",
                ));
            }
            if gateway_map.insert(gateway.eui.clone(), gateway).is_some() {
                return Err(invalid("Gateway jaringan terdaftar ganda"));
            }
        }
        let mut device_map = BTreeMap::new();
        let mut addresses = BTreeSet::new();
        let mut keys = BTreeSet::new();
        for mut device in devices {
            device.dev_eui.make_ascii_lowercase();
            device.join_eui.make_ascii_lowercase();
            device.dev_addr.make_ascii_lowercase();
            let valid_euis = [device.dev_eui.as_str(), device.join_eui.as_str()]
                .iter()
                .all(|e| hex(e, 16) && e.parse::<EUI64>().is_ok());
            let addr_ok = hex(&device.dev_addr, 8)
                && device
                    .dev_addr
                    .parse::<DevAddr>()
                    .is_ok_and(|address| address.is_net_id(net_id));
            if !valid_euis
                || !addr_ok
                || !identifier(&device.key_ref)
                || !keys.insert(device.key_ref.clone())
                || !addresses.insert(device.dev_addr.clone())
            {
                return Err(invalid(
                    "Identitas, DevAddr atau referensi kunci perangkat tidak valid",
                ));
            }
            if device_map.insert(device.dev_eui.clone(), device).is_some() {
                return Err(invalid("DevEUI terdaftar ganda"));
            }
        }
        Ok(Self {
            mode,
            profile,
            region,
            gateways: gateway_map,
            devices: device_map,
        })
    }

    pub fn allows(&self, eui: &str, peer: SocketAddr) -> bool {
        self.gateways.get(eui).is_some_and(|gateway| {
            peer.ip() == gateway.ip && gateway.port.map_or(true, |port| port == peer.port())
        })
    }

    pub fn rf_chain(&self, eui: &str) -> Option<u8> {
        self.gateways.get(eui).map(|g| g.rf_chain)
    }

    pub fn active_device(&self, eui: &str) -> Option<&Device> {
        self.devices.get(eui).filter(|d| !d.archived)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const FIXTURE: &str = include_str!("../../tests/fixtures/network.toml");

    #[test]
    fn monitor_needs_no_profile_and_local_test_requires_complete_profile() {
        let loopback = "127.0.0.1:0".parse().unwrap();
        assert!(NetworkConfig::load(Mode::Monitor, loopback, None)
            .unwrap()
            .is_none());
        assert!(NetworkConfig::load(Mode::LocalTest, loopback, None).is_err());
        for text in [
            String::new(),
            FIXTURE.replace("923200000, 923400000", "923200000, 922800000"),
            FIXTURE.replace("rx2_dr = 2", "rx2_dr = 9"),
            FIXTURE.replace("rf_chain = 0", "rf_chain = 2"),
            FIXTURE.replace("rx_delay_s = 1", "rx_delay_s = 0"),
            FIXTURE.replace("1.0.4", "1.1.0"),
            FIXTURE.replace("127.0.0.1", "192.168.1.2"),
        ] {
            assert!(NetworkConfig::parse(Mode::LocalTest, loopback, &text).is_err());
        }
        assert!(NetworkConfig::parse(
            Mode::LocalTest,
            "192.168.1.1:1701".parse().unwrap(),
            FIXTURE
        )
        .is_err());
        assert!(
            NetworkConfig::parse(Mode::LocalTest, "127.0.0.1:1700".parse().unwrap(), FIXTURE)
                .is_err()
        );
        assert!(
            NetworkConfig::parse(Mode::Radio, "192.168.1.1:1701".parse().unwrap(), FIXTURE)
                .is_err()
        );
    }

    #[test]
    fn only_registered_local_gateway_and_active_device_are_eligible() {
        let network =
            NetworkConfig::parse(Mode::LocalTest, "127.0.0.1:0".parse().unwrap(), FIXTURE).unwrap();
        let eui = "00000000000000a1";
        assert!(network.allows(eui, "127.0.0.1:31001".parse().unwrap()));
        assert!(!network.allows(eui, "127.0.0.1:31002".parse().unwrap()));
        assert!(!network.allows("00000000000000ab", "127.0.0.1:31001".parse().unwrap()));
        assert!(network.active_device("0102030405060708").is_some());
        assert!(network.active_device("0102030405060709").is_none());
        assert_eq!(network.region.get_defaults().rx2_dr, network.profile.rx2_dr);
    }
}
