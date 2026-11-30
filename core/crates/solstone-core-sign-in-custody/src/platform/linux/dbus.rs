// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A small synchronous D-Bus client: just enough of the wire protocol to call
//! methods on the session bus and read their replies. No threads and no async
//! runtime, so it is safe to call from anywhere, including inside one.
//!
//! Every call carries `NO_AUTO_START`: a service that is not already running is
//! never launched on our behalf.

use std::io::{self, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::time::Duration;

const MAX_MESSAGE: usize = 1 << 20;
const MAX_DEPTH: usize = 32;
const MAX_UNRELATED: usize = 256;

const METHOD_CALL: u8 = 1;
const METHOD_RETURN: u8 = 2;
const ERROR: u8 = 3;
const NO_AUTO_START: u8 = 0x2;

const FIELD_PATH: u8 = 1;
const FIELD_INTERFACE: u8 = 2;
const FIELD_MEMBER: u8 = 3;
const FIELD_ERROR_NAME: u8 = 4;
const FIELD_REPLY_SERIAL: u8 = 5;
const FIELD_DESTINATION: u8 = 6;
const FIELD_SIGNATURE: u8 = 8;

/// A D-Bus value of the types this client sends or reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Value {
    Byte(u8),
    Bool(bool),
    U32(u32),
    Str(String),
    Path(String),
    Sig(String),
    Variant(Box<Value>),
    /// Element signature, then the elements.
    Array(String, Vec<Value>),
    Struct(Vec<Value>),
    Entry(Box<Value>, Box<Value>),
    /// A read value of another fixed type (`n q i x t d h`), skipped.
    Other,
}

impl Value {
    pub(super) fn signature(&self) -> io::Result<String> {
        Ok(match self {
            Self::Byte(_) => "y".into(),
            Self::Bool(_) => "b".into(),
            Self::U32(_) => "u".into(),
            Self::Str(_) => "s".into(),
            Self::Path(_) => "o".into(),
            Self::Sig(_) => "g".into(),
            Self::Variant(_) => "v".into(),
            Self::Array(elem, _) => format!("a{elem}"),
            Self::Struct(fields) => {
                let mut sig = String::from("(");
                for field in fields {
                    sig.push_str(&field.signature()?);
                }
                sig.push(')');
                sig
            }
            Self::Entry(key, value) => format!("{{{}{}}}", key.signature()?, value.signature()?),
            Self::Other => return Err(malformed("cannot send an unknown value")),
        })
    }

    pub(super) fn as_path(&self) -> Option<&str> {
        match self {
            Self::Path(path) => Some(path),
            _ => None,
        }
    }

    /// The bytes of an `ay`.
    pub(super) fn as_bytes(&self) -> Option<Vec<u8>> {
        match self {
            Self::Array(elem, items) if elem == "y" => items
                .iter()
                .map(|item| match item {
                    Self::Byte(b) => Some(*b),
                    _ => None,
                })
                .collect(),
            _ => None,
        }
    }
}

/// `ay` from bytes.
pub(super) fn byte_array(bytes: &[u8]) -> Value {
    Value::Array("y".into(), bytes.iter().copied().map(Value::Byte).collect())
}

fn malformed(detail: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, format!("D-Bus: {detail}"))
}

/// Why a call did not return.
#[derive(Debug)]
pub(super) enum CallError {
    /// The bus could not be reached or the exchange broke off.
    Io(io::Error),
    /// The callee answered with a D-Bus error.
    Remote { name: String, message: String },
}

impl std::fmt::Display for CallError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(err) => write!(f, "{err}"),
            Self::Remote { name, message } if message.is_empty() => f.write_str(name),
            Self::Remote { name, message } => write!(f, "{name}: {message}"),
        }
    }
}

impl From<io::Error> for CallError {
    fn from(err: io::Error) -> Self {
        Self::Io(err)
    }
}

/// One authenticated connection to the session bus.
pub(super) struct Bus {
    stream: UnixStream,
    serial: u32,
}

impl Bus {
    /// Connect to this login session's bus and register on it.
    pub(super) fn session(timeout: Duration) -> io::Result<Self> {
        let stream = connect_session()?;
        stream.set_read_timeout(Some(timeout))?;
        stream.set_write_timeout(Some(timeout))?;
        let mut bus = Self { stream, serial: 0 };
        bus.authenticate()?;
        bus.call(
            "org.freedesktop.DBus",
            "/org/freedesktop/DBus",
            "org.freedesktop.DBus",
            "Hello",
            &[],
        )
        .map_err(|err| match err {
            CallError::Io(err) => err,
            CallError::Remote { .. } => io::Error::other(format!("D-Bus Hello: {err}")),
        })?;
        Ok(bus)
    }

    fn authenticate(&mut self) -> io::Result<()> {
        let uid = rustix::process::getuid().as_raw().to_string();
        let hex: String = uid.bytes().map(|b| format!("{b:02x}")).collect();
        self.stream
            .write_all(format!("\0AUTH EXTERNAL {hex}\r\n").as_bytes())?;
        for _ in 0..4 {
            let line = self.read_line()?;
            if line.starts_with("OK") {
                return self.stream.write_all(b"BEGIN\r\n");
            }
            if line.starts_with("DATA") {
                self.stream.write_all(b"DATA\r\n")?;
                continue;
            }
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                format!("D-Bus authentication refused: {line}"),
            ));
        }
        Err(malformed("authentication did not finish"))
    }

    fn read_line(&mut self) -> io::Result<String> {
        let mut line = Vec::new();
        let mut byte = [0u8; 1];
        while !line.ends_with(b"\r\n") {
            if line.len() > 512 {
                return Err(malformed("authentication line too long"));
            }
            self.stream.read_exact(&mut byte)?;
            line.push(byte[0]);
        }
        line.truncate(line.len() - 2);
        String::from_utf8(line).map_err(|_| malformed("authentication line is not text"))
    }

    /// Call a method and return its reply's values.
    pub(super) fn call(
        &mut self,
        destination: &str,
        path: &str,
        interface: &str,
        member: &str,
        args: &[Value],
    ) -> Result<Vec<Value>, CallError> {
        self.serial = self.serial.wrapping_add(1).max(1);
        let serial = self.serial;
        let message = encode_call(serial, destination, path, interface, member, args)?;
        self.stream.write_all(&message)?;
        for _ in 0..MAX_UNRELATED {
            let raw = self.read_message()?;
            let reply = parse_message(&raw)?;
            if reply.reply_serial != Some(serial) {
                // A signal (NameAcquired) or anything else not ours.
                continue;
            }
            match reply.kind {
                METHOD_RETURN => return Ok(reply.body),
                ERROR => {
                    return Err(CallError::Remote {
                        name: reply.error_name.unwrap_or_default(),
                        message: match reply.body.first() {
                            Some(Value::Str(text)) => text.clone(),
                            _ => String::new(),
                        },
                    });
                }
                _ => {}
            }
        }
        Err(CallError::Io(malformed(
            "no reply among unrelated messages",
        )))
    }

    fn read_message(&mut self) -> io::Result<Vec<u8>> {
        let mut fixed = [0u8; 16];
        self.stream.read_exact(&mut fixed)?;
        let total = message_length(&fixed)?;
        let mut raw = vec![0u8; total];
        raw[..16].copy_from_slice(&fixed);
        self.stream.read_exact(&mut raw[16..])?;
        Ok(raw)
    }
}

/// Where this session's bus listens: `DBUS_SESSION_BUS_ADDRESS`, else the
/// login session's `$XDG_RUNTIME_DIR/bus`.
fn connect_session() -> io::Result<UnixStream> {
    let Some(address) = std::env::var_os("DBUS_SESSION_BUS_ADDRESS") else {
        let runtime = std::env::var_os("XDG_RUNTIME_DIR")
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no session bus"))?;
        return UnixStream::connect(PathBuf::from(runtime).join("bus"));
    };
    let address = address.to_string_lossy().into_owned();
    let mut last = io::Error::new(io::ErrorKind::NotFound, "no usable session bus address");
    for target in parse_address(&address) {
        let attempt = match target {
            Target::Path(path) => UnixStream::connect(path),
            Target::Abstract(name) => connect_abstract(&name),
        };
        match attempt {
            Ok(stream) => return Ok(stream),
            Err(err) => last = err,
        }
    }
    Err(last)
}

fn connect_abstract(name: &[u8]) -> io::Result<UnixStream> {
    use std::os::linux::net::SocketAddrExt;
    let addr = std::os::unix::net::SocketAddr::from_abstract_name(name)?;
    UnixStream::connect_addr(&addr)
}

#[derive(Debug, PartialEq, Eq)]
enum Target {
    Path(PathBuf),
    Abstract(Vec<u8>),
}

/// The `unix:` transports in a D-Bus address list, in order.
fn parse_address(address: &str) -> Vec<Target> {
    use std::os::unix::ffi::OsStringExt;
    let mut out = Vec::new();
    for entry in address.split(';') {
        let Some(params) = entry.strip_prefix("unix:") else {
            continue;
        };
        for pair in params.split(',') {
            let Some((key, value)) = pair.split_once('=') else {
                continue;
            };
            let Some(value) = unescape(value) else {
                continue;
            };
            match key {
                "path" => out.push(Target::Path(PathBuf::from(std::ffi::OsString::from_vec(
                    value,
                )))),
                "abstract" => out.push(Target::Abstract(value)),
                _ => {}
            }
        }
    }
    out
}

fn unescape(value: &str) -> Option<Vec<u8>> {
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = std::str::from_utf8(bytes.get(i + 1..i + 3)?).ok()?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    Some(out)
}

fn encode_call(
    serial: u32,
    destination: &str,
    path: &str,
    interface: &str,
    member: &str,
    args: &[Value],
) -> io::Result<Vec<u8>> {
    let mut body = Writer::default();
    let mut signature = String::new();
    for arg in args {
        signature.push_str(&arg.signature()?);
        body.value(arg)?;
    }
    let field = |code: u8, value: Value| {
        Value::Struct(vec![Value::Byte(code), Value::Variant(Box::new(value))])
    };
    let mut fields = vec![
        field(FIELD_PATH, Value::Path(path.into())),
        field(FIELD_INTERFACE, Value::Str(interface.into())),
        field(FIELD_MEMBER, Value::Str(member.into())),
        field(FIELD_DESTINATION, Value::Str(destination.into())),
    ];
    if !signature.is_empty() {
        fields.push(field(FIELD_SIGNATURE, Value::Sig(signature)));
    }
    encode_message(METHOD_CALL, NO_AUTO_START, serial, fields, &body.buf)
}

fn encode_message(
    kind: u8,
    flags: u8,
    serial: u32,
    fields: Vec<Value>,
    body: &[u8],
) -> io::Result<Vec<u8>> {
    let body_len = u32::try_from(body.len()).map_err(|_| malformed("body too long"))?;
    let mut out = Writer::default();
    for byte in [b'l', kind, flags, 1] {
        out.value(&Value::Byte(byte))?;
    }
    out.value(&Value::U32(body_len))?;
    out.value(&Value::U32(serial))?;
    out.value(&Value::Array("(yv)".into(), fields))?;
    out.pad(8);
    out.buf.extend_from_slice(body);
    Ok(out.buf)
}

/// Total length of a message from its first 16 bytes.
fn message_length(fixed: &[u8; 16]) -> io::Result<usize> {
    let big = match fixed[0] {
        b'l' => false,
        b'B' => true,
        _ => return Err(malformed("unknown byte order")),
    };
    if fixed[3] != 1 {
        return Err(malformed("unknown protocol version"));
    }
    let word = |at: usize| {
        let bytes: [u8; 4] = [fixed[at], fixed[at + 1], fixed[at + 2], fixed[at + 3]];
        let n = if big {
            u32::from_be_bytes(bytes)
        } else {
            u32::from_le_bytes(bytes)
        };
        usize::try_from(n).unwrap_or(usize::MAX)
    };
    let header = 16usize.saturating_add(word(12)).next_multiple_of(8);
    let total = header.saturating_add(word(4));
    if total > MAX_MESSAGE {
        return Err(malformed("message too long"));
    }
    Ok(total)
}

#[derive(Debug)]
struct Message {
    kind: u8,
    reply_serial: Option<u32>,
    error_name: Option<String>,
    body: Vec<Value>,
}

fn parse_message(raw: &[u8]) -> io::Result<Message> {
    let fixed: &[u8; 16] = raw
        .get(..16)
        .and_then(|head| head.try_into().ok())
        .ok_or_else(|| malformed("short message"))?;
    if message_length(fixed)? != raw.len() {
        return Err(malformed("message length mismatch"));
    }
    let mut reader = Reader {
        buf: raw,
        pos: 12,
        big: raw[0] == b'B',
    };
    let Value::Array(_, fields) = reader.value(b"a(yv)", 0)? else {
        return Err(malformed("bad header fields"));
    };
    let (mut reply_serial, mut error_name, mut signature) = (None, None, String::new());
    for field in fields {
        let Value::Struct(parts) = field else {
            continue;
        };
        let [Value::Byte(code), Value::Variant(value)] = parts.as_slice() else {
            continue;
        };
        match (*code, value.as_ref()) {
            (FIELD_REPLY_SERIAL, Value::U32(n)) => reply_serial = Some(*n),
            (FIELD_ERROR_NAME, Value::Str(name)) => error_name = Some(name.clone()),
            (FIELD_SIGNATURE, Value::Sig(sig)) => signature.clone_from(sig),
            _ => {}
        }
    }
    reader.align(8)?;
    let mut body = Vec::new();
    for ty in split_types(signature.as_bytes())? {
        body.push(reader.value(ty, 0)?);
    }
    Ok(Message {
        kind: raw[1],
        reply_serial,
        error_name,
        body,
    })
}

fn alignment(code: u8) -> usize {
    match code {
        b'n' | b'q' => 2,
        b'b' | b'i' | b'u' | b'h' | b's' | b'o' | b'a' => 4,
        b'x' | b't' | b'd' | b'(' | b'{' => 8,
        _ => 1,
    }
}

/// End of the single complete type starting at `start`.
fn type_end(sig: &[u8], start: usize) -> io::Result<usize> {
    match sig.get(start).copied() {
        Some(b'a') => type_end(sig, start + 1),
        Some(b'(') => {
            let mut i = start + 1;
            if sig.get(i) == Some(&b')') {
                return Err(malformed("empty struct"));
            }
            while sig.get(i) != Some(&b')') {
                i = type_end(sig, i)?;
            }
            Ok(i + 1)
        }
        Some(b'{') => {
            let key = type_end(sig, start + 1)?;
            let value = type_end(sig, key)?;
            if sig.get(value) != Some(&b'}') {
                return Err(malformed("bad dict entry"));
            }
            Ok(value + 1)
        }
        Some(
            b'y' | b'b' | b'n' | b'q' | b'i' | b'u' | b'x' | b't' | b'd' | b'h' | b's' | b'o'
            | b'g' | b'v',
        ) => Ok(start + 1),
        _ => Err(malformed("bad signature")),
    }
}

/// The complete types of a signature, in order.
fn split_types(sig: &[u8]) -> io::Result<Vec<&[u8]>> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < sig.len() {
        let end = type_end(sig, i)?;
        out.push(&sig[i..end]);
        i = end;
    }
    Ok(out)
}

#[derive(Default)]
struct Writer {
    buf: Vec<u8>,
}

impl Writer {
    fn pad(&mut self, align: usize) {
        while !self.buf.len().is_multiple_of(align) {
            self.buf.push(0);
        }
    }

    fn u32(&mut self, n: u32) {
        self.pad(4);
        self.buf.extend_from_slice(&n.to_le_bytes());
    }

    fn text(&mut self, text: &str) -> io::Result<()> {
        self.u32(u32::try_from(text.len()).map_err(|_| malformed("string too long"))?);
        self.buf.extend_from_slice(text.as_bytes());
        self.buf.push(0);
        Ok(())
    }

    fn value(&mut self, value: &Value) -> io::Result<()> {
        match value {
            Value::Byte(b) => self.buf.push(*b),
            Value::Bool(b) => self.u32(u32::from(*b)),
            Value::U32(n) => self.u32(*n),
            Value::Str(text) | Value::Path(text) => self.text(text)?,
            Value::Sig(sig) => {
                self.buf
                    .push(u8::try_from(sig.len()).map_err(|_| malformed("signature too long"))?);
                self.buf.extend_from_slice(sig.as_bytes());
                self.buf.push(0);
            }
            Value::Variant(inner) => {
                self.value(&Value::Sig(inner.signature()?))?;
                self.value(inner)?;
            }
            Value::Array(elem, items) => {
                self.u32(0);
                let len_at = self.buf.len() - 4;
                self.pad(alignment(elem.as_bytes().first().copied().unwrap_or(b'y')));
                let start = self.buf.len();
                for item in items {
                    self.value(item)?;
                }
                let len = u32::try_from(self.buf.len() - start)
                    .map_err(|_| malformed("array too long"))?;
                self.buf[len_at..len_at + 4].copy_from_slice(&len.to_le_bytes());
            }
            Value::Struct(fields) => {
                self.pad(8);
                for field in fields {
                    self.value(field)?;
                }
            }
            Value::Entry(key, value) => {
                self.pad(8);
                self.value(key)?;
                self.value(value)?;
            }
            Value::Other => return Err(malformed("cannot send an unknown value")),
        }
        Ok(())
    }
}

/// Reads values at absolute offsets in one whole message, so alignment is
/// relative to the message start as the protocol requires.
struct Reader<'a> {
    buf: &'a [u8],
    pos: usize,
    big: bool,
}

impl<'a> Reader<'a> {
    fn align(&mut self, align: usize) -> io::Result<()> {
        let pos = self.pos.next_multiple_of(align);
        if pos > self.buf.len() {
            return Err(malformed("truncated"));
        }
        self.pos = pos;
        Ok(())
    }

    fn take(&mut self, n: usize) -> io::Result<&'a [u8]> {
        let end = self.pos.checked_add(n).filter(|end| *end <= self.buf.len());
        let end = end.ok_or_else(|| malformed("truncated"))?;
        let out = &self.buf[self.pos..end];
        self.pos = end;
        Ok(out)
    }

    fn u32(&mut self) -> io::Result<u32> {
        self.align(4)?;
        let bytes: [u8; 4] = self
            .take(4)?
            .try_into()
            .map_err(|_| malformed("truncated"))?;
        Ok(if self.big {
            u32::from_be_bytes(bytes)
        } else {
            u32::from_le_bytes(bytes)
        })
    }

    fn text(&mut self, len: usize) -> io::Result<String> {
        let bytes = self.take(len)?;
        if self.take(1)? != [0] {
            return Err(malformed("string not terminated"));
        }
        String::from_utf8(bytes.to_vec()).map_err(|_| malformed("string is not UTF-8"))
    }

    /// One value of the single complete type `sig`.
    fn value(&mut self, sig: &[u8], depth: usize) -> io::Result<Value> {
        if depth > MAX_DEPTH {
            return Err(malformed("nested too deeply"));
        }
        let code = *sig.first().ok_or_else(|| malformed("empty type"))?;
        Ok(match code {
            b'y' => Value::Byte(self.take(1)?[0]),
            b'b' => match self.u32()? {
                0 => Value::Bool(false),
                1 => Value::Bool(true),
                _ => return Err(malformed("bad boolean")),
            },
            b'u' => Value::U32(self.u32()?),
            b's' | b'o' => {
                let len = usize::try_from(self.u32()?).map_err(|_| malformed("bad length"))?;
                let text = self.text(len)?;
                if code == b's' {
                    Value::Str(text)
                } else {
                    Value::Path(text)
                }
            }
            b'g' => {
                let len = usize::from(self.take(1)?[0]);
                Value::Sig(self.text(len)?)
            }
            b'v' => {
                let len = usize::from(self.take(1)?[0]);
                let inner = self.text(len)?;
                let types = split_types(inner.as_bytes())?;
                let [ty] = types.as_slice() else {
                    return Err(malformed("variant holds more than one type"));
                };
                Value::Variant(Box::new(self.value(ty, depth + 1)?))
            }
            b'a' => {
                let len = usize::try_from(self.u32()?).map_err(|_| malformed("bad length"))?;
                if len > MAX_MESSAGE {
                    return Err(malformed("array too long"));
                }
                let elem = &sig[1..];
                self.align(alignment(
                    *elem.first().ok_or_else(|| malformed("bad array"))?,
                ))?;
                let end = self
                    .pos
                    .checked_add(len)
                    .filter(|end| *end <= self.buf.len());
                let end = end.ok_or_else(|| malformed("truncated array"))?;
                let mut items = Vec::new();
                while self.pos < end {
                    items.push(self.value(elem, depth + 1)?);
                }
                if self.pos != end {
                    return Err(malformed("array length mismatch"));
                }
                let elem =
                    String::from_utf8(elem.to_vec()).map_err(|_| malformed("bad signature"))?;
                Value::Array(elem, items)
            }
            b'(' => {
                self.align(8)?;
                let inner = sig
                    .get(1..sig.len() - 1)
                    .ok_or_else(|| malformed("bad struct"))?;
                let mut fields = Vec::new();
                for ty in split_types(inner)? {
                    fields.push(self.value(ty, depth + 1)?);
                }
                Value::Struct(fields)
            }
            b'{' => {
                self.align(8)?;
                let inner = sig
                    .get(1..sig.len() - 1)
                    .ok_or_else(|| malformed("bad dict entry"))?;
                let types = split_types(inner)?;
                let [key, value] = types.as_slice() else {
                    return Err(malformed("bad dict entry"));
                };
                let key = self.value(key, depth + 1)?;
                let value = self.value(value, depth + 1)?;
                Value::Entry(Box::new(key), Box::new(value))
            }
            b'n' | b'q' | b'i' | b'h' | b'x' | b't' | b'd' => {
                let size = alignment(code);
                self.align(size)?;
                self.take(size)?;
                Value::Other
            }
            _ => return Err(malformed("bad signature")),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reply(serial: u32, signature: &str, body: &[Value]) -> Vec<u8> {
        let mut writer = Writer::default();
        for value in body {
            writer.value(value).unwrap();
        }
        let field = |code: u8, value: Value| {
            Value::Struct(vec![Value::Byte(code), Value::Variant(Box::new(value))])
        };
        let mut fields = vec![field(FIELD_REPLY_SERIAL, Value::U32(serial))];
        if !signature.is_empty() {
            fields.push(field(FIELD_SIGNATURE, Value::Sig(signature.into())));
        }
        encode_message(METHOD_RETURN, 0, 9, fields, &writer.buf).unwrap()
    }

    #[test]
    fn a_secret_and_item_properties_survive_the_wire() {
        let secret = Value::Struct(vec![
            Value::Path("/org/freedesktop/secrets/session/s1".into()),
            byte_array(&[]),
            byte_array(&[7; 32]),
            Value::Str("application/octet-stream".into()),
        ]);
        let props = Value::Array(
            "{sv}".into(),
            vec![Value::Entry(
                Box::new(Value::Str("org.freedesktop.Secret.Item.Attributes".into())),
                Box::new(Value::Variant(Box::new(Value::Array(
                    "{ss}".into(),
                    vec![Value::Entry(
                        Box::new(Value::Str("application".into())),
                        Box::new(Value::Str("solstone-journal".into())),
                    )],
                )))),
            )],
        );
        let body = [props.clone(), secret.clone(), Value::Bool(true)];
        assert_eq!(props.signature().unwrap(), "a{sv}");
        assert_eq!(secret.signature().unwrap(), "(oayays)");
        let raw = reply(4, "a{sv}(oayays)b", &body);
        let message = parse_message(&raw).unwrap();
        assert_eq!(message.kind, METHOD_RETURN);
        assert_eq!(message.reply_serial, Some(4));
        assert_eq!(message.body, body);
        assert_eq!(message.body[1].clone(), secret);
    }

    #[test]
    fn a_method_call_has_the_header_the_bus_expects() {
        let raw = encode_call(
            3,
            "org.freedesktop.secrets",
            "/org/freedesktop/secrets",
            "org.freedesktop.Secret.Service",
            "ReadAlias",
            &[Value::Str("default".into())],
        )
        .unwrap();
        assert_eq!(&raw[..4], &[b'l', METHOD_CALL, NO_AUTO_START, 1]);
        assert_eq!(u32::from_le_bytes(raw[8..12].try_into().unwrap()), 3);
        let fixed: [u8; 16] = raw[..16].try_into().unwrap();
        assert_eq!(message_length(&fixed).unwrap(), raw.len());
        // Body: "default" as a string, after the 8-aligned header.
        assert!(raw.ends_with(b"\x07\0\0\0default\0"));
    }

    #[test]
    fn a_big_endian_reply_reads() {
        // Method return, reply to serial 2, body "o" = "/".
        let mut raw = vec![b'B', METHOD_RETURN, 0, 1];
        raw.extend_from_slice(&6u32.to_be_bytes()); // body length
        raw.extend_from_slice(&1u32.to_be_bytes()); // serial
        let mut fields = Vec::new();
        fields.extend_from_slice(&[FIELD_REPLY_SERIAL, 1, b'u', 0]);
        fields.extend_from_slice(&2u32.to_be_bytes());
        fields.extend_from_slice(&[FIELD_SIGNATURE, 1, b'g', 0, 1, b'o', 0]);
        raw.extend_from_slice(&u32::try_from(fields.len()).unwrap().to_be_bytes());
        raw.extend_from_slice(&fields);
        while !raw.len().is_multiple_of(8) {
            raw.push(0);
        }
        raw.extend_from_slice(&1u32.to_be_bytes());
        raw.extend_from_slice(b"/\0");
        let message = parse_message(&raw).unwrap();
        assert_eq!(message.reply_serial, Some(2));
        assert_eq!(message.body, vec![Value::Path("/".into())]);
    }

    #[test]
    fn malformed_replies_are_errors_not_panics() {
        let good = reply(
            1,
            "ao",
            &[Value::Array("o".into(), vec![Value::Path("/a".into())])],
        );
        for cut in 16..good.len() {
            let mut bad = good[..cut].to_vec();
            // Keep the declared length consistent so the body parser runs.
            bad.resize(good.len(), 0xff);
            let _ = parse_message(&bad);
        }
        let mut huge = good.clone();
        huge[4..8].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(parse_message(&huge).is_err());
        assert!(type_end(b"a{s", 0).is_err());
        assert!(type_end(b"()", 0).is_err());
        assert_eq!(split_types(b"a{sv}(oayays)b").unwrap().len(), 3);
    }

    #[test]
    fn session_bus_addresses_parse() {
        assert_eq!(
            parse_address("unix:path=/run/user/1000/bus"),
            vec![Target::Path("/run/user/1000/bus".into())]
        );
        assert_eq!(
            parse_address(
                "tcp:host=x,port=1;unix:abstract=/tmp/dbus-Ab%2c1,guid=0f;unix:path=/tmp/b"
            ),
            vec![
                Target::Abstract(b"/tmp/dbus-Ab,1".to_vec()),
                Target::Path("/tmp/b".into())
            ]
        );
    }
}
