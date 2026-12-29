// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

import SolstoneCore
import SwiftUI

struct JournalDevicesPane: View {
    @Bindable var model: JournalDevicesModel

    var body: some View {
        VStack(alignment: .leading, spacing: 20) {
            Text(DevicesCopy.paneTitle)
                .font(.title2.weight(.semibold))

            AXStateCompanion(id: AXID.Journal.Devices.loadState, value: model.loadState.axToken)

            switch model.loadState {
            case .loading:
                loadingContent
            case .loaded:
                loadedContent
            case .empty:
                emptyContent
            case .notRunning:
                unavailableContent(title: DevicesCopy.notRunningTitle, body: DevicesCopy.notRunningBody)
            case .notReady:
                unavailableContent(
                    title: DevicesCopy.notReadyTitle,
                    body: model.loadErrorDetail ?? DevicesCopy.notReadyBody
                )
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .accessibilityElement(children: .contain)
        .accessibilityIdentifier(AXID.Journal.Devices.root)
        .sheet(isPresented: $model.isPairingPresented, onDismiss: {
            model.closePairing()
        }) {
            JournalPairingWindow(model: model)
                .allowsAppQuitWhilePresented()
        }
        .sheet(item: $model.revokeCandidate) { row in
            RevokeConfirmSheet(model: model, row: row)
                .allowsAppQuitWhilePresented()
        }
    }

    private var loadingContent: some View {
        HStack(spacing: 8) {
            ProgressView()
                .scaleEffect(0.7)
            Text(DevicesCopy.loading)
                .foregroundStyle(.secondary)
        }
    }

    private var loadedContent: some View {
        VStack(alignment: .leading, spacing: 18) {
            if model.showsLocalNetworkSection {
                localNetworkSection
            }
            addDeviceButton
            ForEach(model.groups) { group in
                groupView(group)
            }
        }
    }

    private var emptyContent: some View {
        VStack(alignment: .leading, spacing: 12) {
            Text(DevicesCopy.emptyTitle)
                .font(.headline)
            Text(DevicesCopy.emptyBody)
                .foregroundStyle(.secondary)
            if model.showsLocalNetworkSection {
                localNetworkSection
            }
            addDeviceButton
        }
    }

    @ViewBuilder
    private var localNetworkSection: some View {
        if let displayState = model.localNetworkDisplayState {
            VStack(alignment: .leading, spacing: 8) {
                Text(localNetworkHeading(for: displayState))
                    .font(.headline)
                if let note = localNetworkNote(for: displayState) {
                    Text(note)
                        .foregroundStyle(.secondary)
                        .fixedSize(horizontal: false, vertical: true)
                }
                if let error = model.localNetworkError {
                    Text(error)
                        .foregroundStyle(.red)
                        .fixedSize(horizontal: false, vertical: true)
                }
                AXStateCompanion(
                    id: AXID.Journal.Devices.LocalNetwork.statusState,
                    value: displayState.axToken
                )
                AXStateCompanion(
                    id: AXID.Journal.Devices.LocalNetwork.errorState,
                    value: model.localNetworkError ?? ""
                )
                if model.canReopenLocalNetwork {
                    Button(DevicesCopy.localNetworkOpenCta) {
                        Task { await model.openLocalNetwork() }
                    }
                    .disabled(model.localNetworkBusy)
                    .accessibilityIdentifier(AXID.Journal.Devices.LocalNetwork.open)
                }
            }
            .accessibilityElement(children: .contain)
            .accessibilityIdentifier(AXID.Journal.Devices.LocalNetwork.section)
            Divider()
        }
    }

    private func localNetworkHeading(for state: JournalDevicesLocalNetworkState) -> String {
        switch state {
        case .closed:
            return DevicesCopy.localNetworkClosed
        case .open:
            return DevicesCopy.localNetworkOpen
        case .notListening:
            return DevicesCopy.localNetworkNotReachable
        }
    }

    private func localNetworkNote(for state: JournalDevicesLocalNetworkState) -> String? {
        guard model.canReopenLocalNetwork else { return nil }
        switch state {
        case .closed:
            return DevicesCopy.localNetworkClosedNote
        case .open:
            return DevicesCopy.localNetworkClosingNote
        case .notListening:
            return nil
        }
    }

    private func unavailableContent(title: String, body: String) -> some View {
        VStack(alignment: .leading, spacing: 12) {
            Text(title)
                .font(.headline)
            Text(body)
                .foregroundStyle(.secondary)
                .textSelection(.enabled)
            Button(DevicesCopy.tryAgain) {
                Task { await model.loadDevices() }
            }
        }
    }

    private var addDeviceButton: some View {
        Button {
            model.openPairing()
        } label: {
            Label(DevicesCopy.addDevice, systemImage: "plus")
        }
        .accessibilityIdentifier(AXID.Journal.Devices.addDevice)
    }

    private func groupView(_ group: JournalDeviceGroup) -> some View {
        VStack(alignment: .leading, spacing: 10) {
            HStack(spacing: 8) {
                Text(group.title)
                    .font(.headline)
                    .accessibilityIdentifier(groupHeaderID(group))
                Text(verbatim: "\(group.count)")
                    .foregroundStyle(.secondary)
            }
            AXStateCompanion(id: groupCountStateID(group), value: String(group.count))

            VStack(alignment: .leading, spacing: 0) {
                ForEach(group.rows) { row in
                    deviceRow(row)
                    if row.fingerprint != group.rows.last?.fingerprint {
                        Divider()
                    }
                }
            }
        }
    }

    private func deviceRow(_ row: DeviceRow) -> some View {
        VStack(alignment: .leading, spacing: 8) {
            HStack(alignment: .firstTextBaseline, spacing: 12) {
                VStack(alignment: .leading, spacing: 4) {
                    Text(model.displayName(for: row))
                        .font(.body.weight(.medium))
                        .foregroundStyle(model.neverConnected(row) ? .secondary : .primary)
                        .accessibilityIdentifier(AXID.Journal.Devices.Row.label(row.fingerprint))
                    TimelineView(.periodic(from: .now, by: 60.0)) { context in
                        let detail = model.detailLine(for: row, now: context.date)
                        Text(detail)
                            .font(.caption)
                            .foregroundStyle(.secondary)
                        // Intentionally unwrapped so AX state does not contribute row height.
                        AXStateCompanion(
                            id: AXID.Journal.Devices.Row.detailState(row.fingerprint),
                            value: detail
                        )
                    }
                }

                Spacer()

                Button(DevicesCopy.remove) {
                    model.beginRevoke(row)
                }
                .accessibilityIdentifier(AXID.Journal.Devices.Row.revoke(row.fingerprint))
            }
        }
        .padding(.vertical, 10)
        .accessibilityElement(children: .contain)
        .accessibilityIdentifier(AXID.Journal.Devices.Row.container(row.fingerprint))
    }

    private func groupHeaderID(_ group: JournalDeviceGroup) -> String {
        group.id == "peerJournals"
            ? AXID.Journal.Devices.peerJournalsHeader
            : AXID.Journal.Devices.yourDevicesHeader
    }

    private func groupCountStateID(_ group: JournalDeviceGroup) -> String {
        group.id == "peerJournals"
            ? AXID.Journal.Devices.peerJournalsCountState
            : AXID.Journal.Devices.yourDevicesCountState
    }
}

struct RevokeConfirmSheet: View {
    @Bindable var model: JournalDevicesModel
    let row: DeviceRow
    @State private var now = Date()

    var body: some View {
        VStack(alignment: .leading, spacing: 16) {
            let name = model.displayName(for: row)
            let detail = model.detailLine(for: row, now: now)
            Text(DevicesCopy.revokeTitle(name))
                .font(.title3.weight(.semibold))
            let message = DevicesCopy.revokeBody(name, detail: detail)
            Text(message)
                .foregroundStyle(.secondary)
            AXStateCompanion(id: AXID.Journal.Devices.RevokeConfirm.messageState, value: message)

            if let error = model.revokeError {
                Text(error)
                    .foregroundStyle(.red)
            }

            HStack {
                Button(DevicesCopy.cancel) {
                    model.cancelRevoke()
                }
                .disabled(model.isRevoking(row))
                .accessibilityIdentifier(AXID.Journal.Devices.RevokeConfirm.cancel)

                Spacer()

                Button(DevicesCopy.remove) {
                    Task { await model.confirmRevoke() }
                }
                .disabled(model.isRevoking(row))
                .accessibilityIdentifier(AXID.Journal.Devices.RevokeConfirm.confirm)
            }
        }
        .padding(24)
        .frame(width: 380)
        .accessibilityElement(children: .contain)
        .accessibilityIdentifier(AXID.Journal.Devices.RevokeConfirm.dialog)
        .interactiveDismissDisabled(model.isRevoking(row))
    }
}
