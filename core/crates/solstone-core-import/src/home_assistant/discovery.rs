// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Match Home Assistant's DNS-SD record to the address the owner chose.
//! Use a legacy unicast reply port. Ignore every other sender and service.
use super::digest;
use hickory_proto::{
    op::{Message, Query},
    rr::{Name, RData, RecordType},
};
use std::net::{SocketAddr, UdpSocket};
use std::time::{Duration, Instant};

const SERVICE: &str = "_home-assistant._tcp.local.";

fn advertised(message: &Message, port: u16) -> Option<String> {
    let records = || message.answers().iter().chain(message.additionals());
    for srv in records() {
        let Some(RData::SRV(service)) = srv.data() else {
            continue;
        };
        if service.port() != port || !Name::from_ascii(SERVICE).ok()?.zone_of(srv.name()) {
            continue;
        }
        for txt in records().filter(|r| r.name() == srv.name()) {
            let Some(RData::TXT(data)) = txt.data() else {
                continue;
            };
            for raw in data.txt_data() {
                let Some(uuid) = raw.strip_prefix(b"uuid=") else {
                    continue;
                };
                if uuid.len() == 32 && uuid.iter().all(u8::is_ascii_hexdigit) {
                    return Some(digest(std::str::from_utf8(uuid).ok()?));
                }
            }
        }
    }
    None
}

pub(super) fn instance(destination: SocketAddr) -> Option<String> {
    let (bind, group) = if destination.is_ipv4() {
        ("0.0.0.0:0", "224.0.0.251:5353")
    } else {
        ("[::]:0", "[ff02::fb]:5353")
    };
    let socket = UdpSocket::bind(bind).ok()?;
    if destination.is_ipv4() {
        socket.set_multicast_ttl_v4(255).ok()?;
    }
    let query = Message::new()
        .add_query(Query::query(
            Name::from_ascii(SERVICE).ok()?,
            RecordType::PTR,
        ))
        .to_vec()
        .ok()?;
    socket.send_to(&query, group).ok()?;
    let deadline = Instant::now() + Duration::from_millis(850);
    let mut buf = [0; 8192];
    while let Some(left) = deadline.checked_duration_since(Instant::now()) {
        socket.set_read_timeout(Some(left)).ok()?;
        let (size, from) = socket.recv_from(&mut buf).ok()?;
        if from.ip() == destination.ip()
            && from.port() == 5353
            && let Ok(response) = Message::from_vec(&buf[..size])
            && let Some(id) = advertised(&response, destination.port())
        {
            return Some(id);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use hickory_proto::rr::{
        Record,
        rdata::{SRV, TXT},
    };
    #[test]
    fn only_the_addressed_service_port_supplies_identity() {
        let mut m = Message::new();
        let service = Name::from_ascii(format!("House.{SERVICE}")).unwrap();
        m.add_additional(Record::from_rdata(
            service.clone(),
            120,
            RData::SRV(SRV::new(0, 0, 8123, Name::root())),
        ));
        let uuid = "a".repeat(32);
        m.add_additional(Record::from_rdata(
            service,
            120,
            RData::TXT(TXT::new(vec![format!("uuid={uuid}")])),
        ));
        assert_eq!(advertised(&m, 8123), Some(digest(&uuid)));
        assert!(advertised(&m, 8100).is_none());
    }
}
