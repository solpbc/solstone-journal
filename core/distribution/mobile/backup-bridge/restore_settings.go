// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

package main

import (
	"bytes"
	"context"
	"crypto/rand"
	"crypto/sha256"
	"crypto/subtle"
	"encoding/hex"
	"encoding/json"
	"errors"
	"fmt"
	"os"
	"strings"
	"sync"
	"time"

	"github.com/restic/restic/internal/data"
	"github.com/restic/restic/internal/repository"
	"github.com/restic/restic/internal/restic"
)

var (
	errRestoreSettings     = errors.New("journal recovery material unavailable")
	errRetiredKey          = errors.New("no current journal backup")
	errSettingsUnavailable = errors.New("settings unavailable")
	errMissingKey          = errors.New("missing journal recovery material")
)

// What else the journal's recovery key opens. No restore may drop one.
var recoveryBindings = [...]string{"pds_recovery_bound", "bundles_recovery_bound"}

// What opened saved bundles before the recovery key was changed. A drive that
// was away then still needs it, so no restore may drop any of it either. It's
// made the same way in solstone-core-backup.
const (
	earlierSecrets = "earlier_bundle_secrets"
	secretPurpose  = "solstone archive trial 1"
)

type earlierSecret struct {
	Until  int64  `json:"until"`
	Secret string `json:"secret"`
}

// Everything that any copy of the settings has, and the secret of the key that
// an older copy of the journal still had.
func keepEarlierSecrets(backup, newer journalSettings, known []journalSettings, key, current string, now time.Time) error {
	var all []earlierSecret
	seen := make(map[string]bool)
	keep := func(secrets []earlierSecret) {
		for _, one := range secrets {
			if !seen[one.Secret] {
				seen[one.Secret] = true
				all = append(all, one)
			}
		}
	}
	for _, settings := range append([]journalSettings{backup, newer}, known...) {
		var secrets []earlierSecret
		if kept := settings[earlierSecrets]; kept != nil && json.Unmarshal(kept, &secrets) != nil {
			return errRestoreSettings
		}
		keep(secrets)
	}
	isBound := newer["bundles_recovery_bound"] != nil || backup["bundles_recovery_bound"] != nil
	if isBound && key != current {
		secret := sha256.Sum256([]byte(secretPurpose + "\n" + key + "\n"))
		keep([]earlierSecret{{Until: now.Unix(), Secret: hex.EncodeToString(secret[:])}})
	}
	if len(all) == 0 {
		return nil
	}
	kept, err := json.Marshal(all)
	backup[earlierSecrets] = kept
	return err
}

type rotationNote struct {
	ID        string `json:"original_key_id"`
	Candidate string `json:"candidate_binding"`
	Setup     string `json:"setup_fingerprint"`
	Execution struct {
		Mode       string `json:"mode"`
		Repository string `json:"repository"`
		Backend    string `json:"backend"`
		Credential string `json:"credential_binding"`
	} `json:"execution"`
}

func parseRotationNote(raw json.RawMessage) (rotationNote, bool) {
	var note rotationNote
	decoder := json.NewDecoder(bytes.NewReader(raw))
	decoder.DisallowUnknownFields()
	if decoder.Decode(&note) != nil {
		return note, false
	}
	e := note.Execution
	return note, lowerHexID(note.ID) && lowerHexID(note.Candidate) && lowerHexID(note.Setup) &&
		lowerHexID(e.Credential) && (e.Mode == "byo" || e.Mode == "operated") &&
		strings.TrimSpace(e.Repository) != "" && strings.TrimSpace(e.Backend) != ""
}

// A snapshot taken during replacement can outlive removal of the old key.
// Read storage under the restore lock. Never remove a key during restore.
func settleSnapshotKey(ctx context.Context, repo *repository.Repository, location string, backup journalSettings) error {
	raw := backup["pending_key_revocation"]
	if raw == nil {
		return nil
	}
	note, ok := parseRotationNote(raw)
	if !ok || backup["deferred_key_revocation"] != nil {
		return errRestoreSettings
	}
	count := 0
	err := repo.List(ctx, restic.KeyFile, func(id restic.ID, _ int64) error {
		count++
		if id.String() == note.ID || count > maxKeyFiles {
			return errRestoreSettings
		}
		return nil
	})
	if err != nil || count == 0 {
		return errRestoreSettings
	}
	if note.Execution.Backend != "s3" || note.Execution.Repository != location {
		backup["deferred_key_revocation"] = raw
	}
	delete(backup, "pending_key_revocation")
	return nil
}

// A retry can outlive the snapshot that supplied the binding. A matching
// password alone does not prove that the journal was never bound.
func retainedSettings(root *os.Root) (journalSettings, error) {
	file, err := root.Open("config/journal.json")
	if os.IsNotExist(err) {
		return nil, nil
	}
	if err != nil {
		return nil, err
	}
	defer file.Close()
	info, err := file.Stat()
	if err != nil || !info.Mode().IsRegular() || info.Size() > 1024*1024 {
		return nil, errRestoreSettings
	}
	var doc struct {
		Backup journalSettings `json:"backup"`
	}
	if json.NewDecoder(file).Decode(&doc) != nil {
		return nil, errRestoreSettings
	}
	return doc.Backup, nil
}

type journalSettings map[string]json.RawMessage

func readSettings(ctx context.Context, repo *repository.Repository, location string, id restic.ID, s *data.Snapshot) (journalSettings, journalSettings, string, error) {
	if len(s.Paths) == 0 || !validateRootedSelector(s.Paths[0]) {
		return nil, nil, "", errRestoreSettings
	}
	raw := snapshotSettings(ctx, repo, id, s.Paths[0])
	defer zeroBytes(raw)
	var doc, backup journalSettings
	var key string
	if raw == nil {
		return nil, nil, "", errSettingsUnavailable
	}
	if json.Unmarshal(raw, &doc) != nil || json.Unmarshal(doc["backup"], &backup) != nil {
		return nil, nil, "", errRestoreSettings
	}
	if err := settleSnapshotKey(ctx, repo, location, backup); err != nil {
		return nil, nil, "", err
	}
	if backup["recovery_key"] == nil {
		return nil, nil, "", errMissingKey
	}
	if json.Unmarshal(backup["recovery_key"], &key) != nil || len(key) != 64 {
		return nil, nil, "", errRestoreSettings
	}
	for _, c := range key {
		if !strings.ContainsRune("0123456789ABCDEFGHJKMNPQRSTVWXYZ", c) {
			return nil, nil, "", errRestoreSettings
		}
	}
	return doc, backup, key, nil
}

// The app holds an admitted target. Its durable obligation pins the
// journal whose binding must survive a second catalog read and any retry.
func restoreLineage(root *os.Root, selected restic.ID) ([]string, error) {
	info, err := root.Lstat(wholeJournalRestoreFile)
	if err != nil || !info.Mode().IsRegular() || info.Size() > 8192 {
		return nil, errSettingsUnavailable
	}
	raw, err := root.ReadFile(wholeJournalRestoreFile)
	var obligation struct {
		Snapshot string   `json:"snapshot_id"`
		Settings []string `json:"settings_lineage"`
	}
	if err != nil || json.Unmarshal(raw, &obligation) != nil || obligation.Snapshot != selected.String() || len(obligation.Settings) == 0 {
		return nil, errSettingsUnavailable
	}
	return obligation.Settings, nil
}

func lineage(id restic.ID, s *data.Snapshot) string {
	if s.Original != nil {
		return s.Original.String()
	}
	return id.String()
}

// The password authenticates the repository and checks the current snapshot.
// Only data from the two authenticated journal trees can reach the target.
func restoreSettings(ctx context.Context, repo *repository.Repository, location string, id restic.ID, selected *data.Snapshot, password []byte, root *os.Root, admitted bool) ([]byte, error) {
	doc, backup, key, err := readSettings(ctx, repo, location, id, selected)
	if err != nil {
		return nil, err
	}
	// Every latest journal observed on an attempt stays required. A
	// later retry must not forget a binding seen before an interruption.
	type evidence struct {
		id       restic.ID
		snapshot *data.Snapshot
	}
	pinned := make(map[string]evidence)
	if admitted {
		pins, err := restoreLineage(root, id)
		if err != nil {
			return nil, err
		}
		for _, pin := range pins {
			if !lowerHexID(pin) {
				return nil, errSettingsUnavailable
			}
			pinned[pin] = evidence{}
		}
		if pin := lineage(id, selected); pin != "" {
			if _, ok := pinned[pin]; ok {
				pinned[pin] = evidence{id, selected}
			}
		}
	}
	var mu sync.Mutex
	latest, latestID := selected, id
	count, tie := 0, false
	err = data.ForAllSnapshots(ctx, repo, repo, nil, func(other restic.ID, s *data.Snapshot, err error) error {
		if err != nil {
			return err
		}
		mu.Lock()
		defer mu.Unlock()
		count++
		if count > maxSnapshotCount {
			return errResourceLimit
		}
		if other == id {
			return nil
		}
		if len(s.Tags) == 1 && (s.Tags[0] == archiveKeepTag || s.Tags[0] == offloadKeepTag) {
			return nil
		}
		if len(s.Tags) != 0 && !(len(s.Tags) == 1 && s.Tags[0] == "solstone-kept-before-restore") {
			return errRestoreSettings
		}
		pin := lineage(other, s)
		if seen, ok := pinned[pin]; ok {
			if seen.snapshot != nil {
				return errRestoreSettings
			}
			pinned[pin] = evidence{other, s}
		}
		if s.Time.After(latest.Time) {
			latest, latestID, tie = s, other, false
		} else if s.Time.Equal(latest.Time) {
			tie = true
		}
		return nil
	})
	if err != nil || tie {
		return nil, errRestoreSettings
	}
	// If a new backup appeared between the caller's listing and this
	// one, retry with its lineage recorded before using its settings.
	if admitted {
		if _, ok := pinned[lineage(latestID, latest)]; !ok {
			return nil, errSettingsUnavailable
		}
		for _, seen := range pinned {
			if seen.snapshot == nil {
				return nil, errSettingsUnavailable
			}
		}
	}
	retained, err := retainedSettings(root)
	if err != nil {
		return nil, err
	}
	if retained["pending_key_revocation"] != nil {
		return nil, errRestoreSettings
	}
	known := []journalSettings{retained}
	newer, current := backup, key
	if latestID != id {
		_, newer, current, err = readSettings(ctx, repo, location, latestID, latest)
		if err != nil {
			return nil, err
		}
	}
	if subtle.ConstantTimeCompare([]byte(current), password) != 1 {
		return nil, errRetiredKey
	}
	for _, seen := range pinned {
		if seen.id == id || seen.id == latestID {
			continue
		}
		_, prior, priorKey, err := readSettings(ctx, repo, location, seen.id, seen.snapshot)
		if err != nil {
			return nil, err
		}
		if subtle.ConstantTimeCompare([]byte(priorKey), password) != 1 {
			return nil, errRetiredKey
		}
		known = append(known, prior)
	}
	// Even matching settings must never be truncated in place. A crash
	// must leave either a readable prior binding or the entire new config.
	if err := keepEarlierSecrets(backup, newer, known, key, current, time.Now()); err != nil {
		return nil, err
	}
	if err := carryDepartures(backup, newer, known, key != current); err != nil {
		return nil, err
	}
	var deferred *rotationNote
	var agreed json.RawMessage
	for _, settings := range append(known[1:], newer, backup) {
		if raw := settings["deferred_key_revocation"]; raw != nil {
			note, ok := parseRotationNote(raw)
			var held string
			if !ok || (deferred != nil && *deferred != note) || json.Unmarshal(settings["recovery_key"], &held) != nil || held != current {
				return nil, errRestoreSettings
			}
			deferred = &note
			agreed = raw
		}
	}
	if raw := retained["deferred_key_revocation"]; raw != nil {
		note, ok := parseRotationNote(raw)
		if !ok || deferred == nil || *deferred != note {
			return nil, errRestoreSettings
		}
	}
	if agreed != nil {
		backup["deferred_key_revocation"] = agreed
	}
	backup["recovery_key"] = newer["recovery_key"]
	for _, settings := range append(known, newer, backup) {
		for _, binding := range recoveryBindings {
			if settings[binding] != nil {
				backup[binding] = json.RawMessage("true")
			}
		}
	}
	doc["backup"], err = json.Marshal(backup)
	if err != nil {
		return nil, err
	}
	return json.Marshal(doc)
}

// Only an explicit decision in the latest journal can supersede a note
// from the selected snapshot. Other records still protect future joins.
func carryDepartures(backup, newer journalSettings, known []journalSettings, replaced bool) error {
	ids := make([]string, 0)
	seen := make(map[string]bool)
	add := func(settings journalSettings) error {
		raw := settings["left_behind_key_ids"]
		if raw == nil {
			return nil
		}
		var history []string
		if json.Unmarshal(raw, &history) != nil || history == nil {
			return errRestoreSettings
		}
		for _, id := range history {
			if !lowerHexID(id) {
				return errRestoreSettings
			}
			if !seen[id] {
				ids = append(ids, id)
				seen[id] = true
			}
		}
		return nil
	}
	if err := add(newer); err != nil {
		return err
	}
	if raw := backup["deferred_key_revocation"]; replaced && raw != nil {
		note, ok := parseRotationNote(raw)
		if !ok || !seen[note.ID] {
			return errRestoreSettings
		}
		delete(backup, "deferred_key_revocation")
	}
	for _, settings := range append(known, backup) {
		if err := add(settings); err != nil {
			return err
		}
	}
	if len(ids) != 0 {
		backup["left_behind_key_ids"], _ = json.Marshal(ids)
	}
	return nil
}

// Never expose the old credential, including on a failed or interrupted copy.
func publishRestoreSettings(root *os.Root, body []byte) error {
	info, err := root.Lstat("config")
	if err != nil || !info.IsDir() {
		return errRestoreSettings
	}
	dir, err := root.OpenRoot("config")
	if err != nil {
		return err
	}
	defer dir.Close()
	var nonce [16]byte
	rand.Read(nonce[:])
	name := fmt.Sprintf(".tmp-journal-restore-%x", nonce)
	f, err := dir.OpenFile(name, os.O_CREATE|os.O_WRONLY|os.O_EXCL, 0600)
	if err != nil {
		return err
	}
	defer dir.Remove(name)
	_, err = f.Write(body)
	if err == nil {
		err = f.Sync()
	}
	if err = errors.Join(err, f.Close()); err != nil {
		return err
	}
	if err = dir.Rename(name, "journal.json"); err != nil {
		return err
	}
	d, err := dir.Open(".")
	if err != nil {
		return err
	}
	return errors.Join(d.Sync(), d.Close())
}
