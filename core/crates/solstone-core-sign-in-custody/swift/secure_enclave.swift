// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// Secure Enclave key agreement for the sign-in custody store, exposed to Rust
// through a small C ABI. Only the enclave operations live here: key creation,
// restoring a key from its wrapped representation, and ECDH with a peer
// public key. Key derivation and sealing happen on the Rust side.
//
// The enclave key is never stored in the Keychain. Its `dataRepresentation`
// is an opaque blob that only this Mac's Secure Enclave can turn back into a
// usable key; the caller keeps that blob in a file.
//
// Every function writes only into caller-provided buffers and returns one of
// the status codes below. The codes are mirrored in `src/platform/macos/ffi.rs`.

import CryptoKit
import Foundation
import Security

private let statusOK: Int32 = 0
/// This Mac has no usable Secure Enclave.
private let statusNoEnclave: Int32 = 1
/// The enclave answered and refused the key blob or the peer key.
private let statusRefused: Int32 = 2
/// The enclave could not be reached or failed in a way that may pass.
private let statusFailed: Int32 = 3
/// A null pointer or a buffer that is too small.
private let statusBadArgument: Int32 = 4

/// Length of an uncompressed (X9.63) P-256 public key.
private let publicKeyLength = 65
/// Length of a P-256 ECDH shared secret.
private let sharedSecretLength = 32

private func writeDetail(
    _ text: String,
    _ out: UnsafeMutablePointer<UInt8>?,
    _ cap: Int,
    _ len: UnsafeMutablePointer<Int>?
) {
    guard let out, let len, cap > 0 else { return }
    let bytes = Array(text.utf8.prefix(cap))
    bytes.withUnsafeBufferPointer { src in
        if let base = src.baseAddress {
            out.update(from: base, count: src.count)
        }
    }
    len.pointee = bytes.count
}

private func describe(_ error: Error) -> String {
    let ns = error as NSError
    return "\(ns.domain) \(ns.code): \(error)"
}

/// Errors that mean "not now" rather than "never here": the enclave or its
/// token service could not be reached, or the key's protection class is not
/// yet satisfied. Anything else from the enclave is a refusal.
private func isTransient(_ error: Error) -> Bool {
    let ns = error as NSError
    switch ns.domain {
    case "CryptoTokenKit":
        // TKErrorCode: communicationError, canceledByUser, tokenNotFound,
        // authenticationNeeded.
        return [-2, -4, -7, -9].contains(ns.code)
    case NSOSStatusErrorDomain:
        return ns.code == Int(errSecInteractionNotAllowed) || ns.code == Int(errSecNotAvailable)
    case NSCocoaErrorDomain:
        // The connection to the token service was interrupted or invalidated.
        return ns.code == NSXPCConnectionInterrupted || ns.code == NSXPCConnectionInvalid
    default:
        return false
    }
}

/// 1 when this process can use a Secure Enclave, else 0.
@_cdecl("solstone_se_is_available")
public func solstoneSeIsAvailable() -> Int32 {
    SecureEnclave.isAvailable ? 1 : 0
}

/// Create an enclave key agreement key usable after the first unlock, on this
/// device only, with no user presence. Writes its wrapped representation to
/// `keyOut` (length to `keyLen`) and its X9.63 public key to `publicOut`
/// (exactly 65 bytes).
@_cdecl("solstone_se_create")
public func solstoneSeCreate(
    _ keyOut: UnsafeMutablePointer<UInt8>?,
    _ keyCap: Int,
    _ keyLen: UnsafeMutablePointer<Int>?,
    _ publicOut: UnsafeMutablePointer<UInt8>?,
    _ publicCap: Int,
    _ detailOut: UnsafeMutablePointer<UInt8>?,
    _ detailCap: Int,
    _ detailLen: UnsafeMutablePointer<Int>?
) -> Int32 {
    guard let keyOut, let keyLen, let publicOut, publicCap >= publicKeyLength else {
        return statusBadArgument
    }
    guard SecureEnclave.isAvailable else { return statusNoEnclave }
    var acError: Unmanaged<CFError>?
    guard
        let access = SecAccessControlCreateWithFlags(
            nil,
            kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly,
            .privateKeyUsage,
            &acError
        )
    else {
        let error = acError?.takeRetainedValue()
        writeDetail("access control: \(String(describing: error))", detailOut, detailCap, detailLen)
        return statusFailed
    }
    do {
        let key = try SecureEnclave.P256.KeyAgreement.PrivateKey(
            compactRepresentable: false,
            accessControl: access
        )
        let data = key.dataRepresentation
        let pub = key.publicKey.x963Representation
        guard data.count <= keyCap, pub.count == publicKeyLength else {
            writeDetail("key representation is \(data.count) bytes", detailOut, detailCap, detailLen)
            return statusBadArgument
        }
        data.copyBytes(to: keyOut, count: data.count)
        pub.copyBytes(to: publicOut, count: pub.count)
        keyLen.pointee = data.count
        return statusOK
    } catch {
        writeDetail(describe(error), detailOut, detailCap, detailLen)
        return statusFailed
    }
}

/// Restore the enclave key from `keyData` and agree with the X9.63 P-256
/// public key `peer`. Writes the 32-byte shared secret to `secretOut`.
///
/// `keyData` must be a representation `solstone_se_create` produced, checked
/// intact by the caller: on some damaged representations CryptoKit traps the
/// calling process, and the system token service can crash on others.
@_cdecl("solstone_se_agree")
public func solstoneSeAgree(
    _ keyData: UnsafePointer<UInt8>?,
    _ keyDataLen: Int,
    _ peer: UnsafePointer<UInt8>?,
    _ peerLen: Int,
    _ secretOut: UnsafeMutablePointer<UInt8>?,
    _ secretCap: Int,
    _ detailOut: UnsafeMutablePointer<UInt8>?,
    _ detailCap: Int,
    _ detailLen: UnsafeMutablePointer<Int>?
) -> Int32 {
    guard let keyData, let peer, let secretOut, secretCap >= sharedSecretLength else {
        return statusBadArgument
    }
    guard SecureEnclave.isAvailable else { return statusNoEnclave }
    let peerKey: P256.KeyAgreement.PublicKey
    do {
        peerKey = try P256.KeyAgreement.PublicKey(
            x963Representation: Data(bytes: peer, count: peerLen)
        )
    } catch {
        writeDetail("peer key: \(describe(error))", detailOut, detailCap, detailLen)
        return statusRefused
    }
    let key: SecureEnclave.P256.KeyAgreement.PrivateKey
    do {
        key = try SecureEnclave.P256.KeyAgreement.PrivateKey(
            dataRepresentation: Data(bytes: keyData, count: keyDataLen)
        )
    } catch {
        writeDetail("restore: \(describe(error))", detailOut, detailCap, detailLen)
        return isTransient(error) ? statusFailed : statusRefused
    }
    do {
        let secret = try key.sharedSecretFromKeyAgreement(with: peerKey)
        let count = secret.withUnsafeBytes { raw -> Int in
            guard raw.count == sharedSecretLength else { return raw.count }
            UnsafeMutableRawPointer(secretOut).copyMemory(from: raw.baseAddress!, byteCount: raw.count)
            return raw.count
        }
        guard count == sharedSecretLength else {
            writeDetail("shared secret is \(count) bytes", detailOut, detailCap, detailLen)
            return statusFailed
        }
        return statusOK
    } catch {
        writeDetail("agree: \(describe(error))", detailOut, detailCap, detailLen)
        return isTransient(error) ? statusFailed : statusRefused
    }
}
