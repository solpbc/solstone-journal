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
const HEADER_BYTES: usize = 12;
const MIN_QUERY_BYTES: usize = 5;
const MIN_RECORD_BYTES: usize = 11;

#[derive(Debug, PartialEq, Eq)]
enum DecodeError {
    HeaderCountsExceedLength,
    MalformedMessage,
}

/// Reject packets whose RFC 1035 header counts cannot physically fit in the
/// remaining bytes (each query is >= 5 bytes, each resource record >= 11 bytes)
/// before handing them to `hickory_proto::op::Message::from_vec`.
fn header_counts_fit(packet: &[u8]) -> bool {
    let Some(body) = packet.len().checked_sub(HEADER_BYTES) else {
        return false;
    };
    let qd = usize::from(u16::from_be_bytes([packet[4], packet[5]]));
    let an = usize::from(u16::from_be_bytes([packet[6], packet[7]]));
    let ns = usize::from(u16::from_be_bytes([packet[8], packet[9]]));
    let ar = usize::from(u16::from_be_bytes([packet[10], packet[11]]));
    qd.checked_mul(MIN_QUERY_BYTES)
        .and_then(|q| {
            an.checked_add(ns)?
                .checked_add(ar)?
                .checked_mul(MIN_RECORD_BYTES)?
                .checked_add(q)
        })
        .is_some_and(|min_bytes| min_bytes <= body)
}

fn decode_response(packet: &[u8]) -> Result<Message, DecodeError> {
    if !header_counts_fit(packet) {
        return Err(DecodeError::HeaderCountsExceedLength);
    }
    Message::from_vec(packet).map_err(|_| DecodeError::MalformedMessage)
}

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
            && let Ok(response) = decode_response(&buf[..size])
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
    use hickory_proto::{
        op::MessageType,
        rr::{
            Record,
            rdata::{PTR, SRV, TXT},
        },
    };

    fn packet_with_counts(qd: u16, an: u16, ns: u16, ar: u16, body: &[u8]) -> Vec<u8> {
        let mut packet = Vec::with_capacity(HEADER_BYTES + body.len());
        packet.extend_from_slice(&0x4242u16.to_be_bytes());
        packet.extend_from_slice(&0x8400u16.to_be_bytes());
        packet.extend_from_slice(&qd.to_be_bytes());
        packet.extend_from_slice(&an.to_be_bytes());
        packet.extend_from_slice(&ns.to_be_bytes());
        packet.extend_from_slice(&ar.to_be_bytes());
        packet.extend_from_slice(body);
        packet
    }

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

    #[test]
    fn realistic_mdns_response_round_trips_through_decode_response() {
        let mut m = Message::new();
        m.set_id(0x1234)
            .set_message_type(MessageType::Response)
            .set_authoritative(true);
        let service_type = Name::from_ascii(SERVICE).unwrap();
        let instance = Name::from_ascii(format!("House.{SERVICE}")).unwrap();
        let host = Name::from_ascii("homeassistant.local.").unwrap();
        m.add_answer(Record::from_rdata(
            service_type,
            120,
            RData::PTR(PTR(instance.clone())),
        ));
        m.add_additional(Record::from_rdata(
            instance.clone(),
            120,
            RData::SRV(SRV::new(0, 0, 8123, host)),
        ));
        let uuid = "b".repeat(32);
        m.add_additional(Record::from_rdata(
            instance,
            120,
            RData::TXT(TXT::new(vec![format!("uuid={uuid}")])),
        ));

        let wire = m.to_vec().unwrap();
        assert_eq!(&wire[0..2], &0x1234u16.to_be_bytes());
        assert_eq!(u16::from_be_bytes([wire[2], wire[3]]) & 0x8400, 0x8400);
        assert!(header_counts_fit(&wire));

        let decoded = decode_response(&wire).expect("valid mDNS response decodes");
        assert_eq!(advertised(&decoded, 8123), Some(digest(&uuid)));
        assert!(advertised(&decoded, 8100).is_none());
    }

    #[test]
    fn decode_response_rejects_short_and_inflated_header_counts_before_parsing() {
        for short in [&[][..], &[0u8; 11][..]] {
            assert!(!header_counts_fit(short));
            assert_eq!(
                decode_response(short),
                Err(DecodeError::HeaderCountsExceedLength)
            );
        }

        for (qd, an, ns, ar) in [
            (u16::MAX, 0, 0, 0),
            (0, u16::MAX, 0, 0),
            (0, 0, u16::MAX, 0),
            (0, 0, 0, u16::MAX),
            (u16::MAX, u16::MAX, u16::MAX, u16::MAX),
        ] {
            let crafted = packet_with_counts(qd, an, ns, ar, &[]);
            assert!(!header_counts_fit(&crafted));
            assert_eq!(
                decode_response(&crafted),
                Err(DecodeError::HeaderCountsExceedLength)
            );
        }

        for (qd, an, ns, ar, min_body) in [
            (1, 0, 0, 0, MIN_QUERY_BYTES),
            (0, 1, 0, 0, MIN_RECORD_BYTES),
            (0, 0, 1, 0, MIN_RECORD_BYTES),
            (0, 0, 0, 1, MIN_RECORD_BYTES),
            (1, 1, 0, 0, MIN_QUERY_BYTES + MIN_RECORD_BYTES),
        ] {
            let too_short = packet_with_counts(qd, an, ns, ar, &vec![0u8; min_body - 1]);
            assert!(!header_counts_fit(&too_short));
            assert_eq!(
                decode_response(&too_short),
                Err(DecodeError::HeaderCountsExceedLength)
            );

            let exact_fit = packet_with_counts(qd, an, ns, ar, &vec![0u8; min_body]);
            assert!(header_counts_fit(&exact_fit));
        }
    }

    #[test]
    fn decode_response_distinguishes_malformed_body_when_counts_fit() {
        let bad_query = packet_with_counts(1, 0, 0, 0, &[0xFF, 0, 0, 0, 0]);
        assert!(header_counts_fit(&bad_query));
        assert_eq!(
            decode_response(&bad_query),
            Err(DecodeError::MalformedMessage)
        );

        let bad_answer = packet_with_counts(0, 1, 0, 0, &[0xC0, 0xFF, 0, 1, 0, 1, 0, 0, 0, 0, 0]);
        assert!(header_counts_fit(&bad_answer));
        assert_eq!(
            decode_response(&bad_answer),
            Err(DecodeError::MalformedMessage)
        );
    }
}
