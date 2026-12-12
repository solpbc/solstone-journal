// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

package main

import (
	"bytes"
	"context"
	"encoding/hex"
	"encoding/json"
	"io"
	"os"
	"path/filepath"
	"strconv"
	"strings"
	"sync"
	"unicode/utf8"

	"github.com/restic/restic/internal/filter"
)

// The v1 policy is a JSON array of journal-relative restic exclusion patterns.
// There is no environment expansion, file loading, negation or source authority
// in this input. The caller resolves its retained exclude file before dispatch.
const (
	maxSnapshotSelectionBytes = 8 * 1024 * 1024
	maxSnapshotExclusions     = 65536
	maxSnapshotPatternDepth   = 64
)

type snapshotSelection struct {
	patterns   []filter.Pattern
	digest     []byte
	pendingTag string
	mu         sync.Mutex
	err        error
}

func parseSnapshotSelection(input []byte) (*snapshotSelection, int32) {
	if len(input) > maxSnapshotSelectionBytes {
		return nil, StatusCapExceeded
	}
	if len(input) == 0 || !utf8.Valid(input) || bytes.IndexByte(input, 0) >= 0 {
		return nil, StatusInvalidArgument
	}
	if !snapshotSelectionUnicode(input) {
		return nil, StatusInvalidArgument
	}
	// Legacy callers pass a bare list. Journal calls also require a
	// matching regular settings file in the finished, encrypted tree.
	var digest []byte
	var policy struct {
		Patterns json.RawMessage `json:"patterns"`
		Digest   string          `json:"journal_key_digest"`
		Tag      string          `json:"pending_photo_tag"`
	}
	if input[0] == '{' {
		if json.Unmarshal(input, &policy) != nil || len(policy.Tag) == 0 || len(policy.Tag) > 1024 {
			return nil, StatusInvalidArgument
		}
		hash, err := hex.DecodeString(policy.Digest)
		if err != nil || len(hash) != 32 {
			return nil, StatusInvalidArgument
		}
		digest = hash
		input = policy.Patterns
	}
	decoder := json.NewDecoder(bytes.NewReader(input))
	opening, err := decoder.Token()
	if err != nil || opening != json.Delim('[') {
		return nil, StatusInvalidArgument
	}
	var rooted []string
	for decoder.More() {
		if len(rooted) == maxSnapshotExclusions {
			return nil, StatusCapExceeded
		}
		var pattern string
		if decoder.Decode(&pattern) != nil {
			return nil, StatusInvalidArgument
		}
		if len(pattern) > maxPathLen {
			return nil, StatusCapExceeded
		}
		if pattern == "" || strings.HasPrefix(pattern, "/") || strings.HasPrefix(pattern, "!") ||
			strings.ContainsAny(pattern, "\x00\r\n") {
			return nil, StatusInvalidArgument
		}
		parts := strings.Split(pattern, "/")
		if len(parts) > maxSnapshotPatternDepth {
			return nil, StatusCapExceeded
		}
		recursive := 0
		for _, part := range parts {
			if part == "" || part == "." || part == ".." {
				return nil, StatusInvalidArgument
			}
			if part == "**" {
				recursive++
				if recursive > 1 {
					return nil, StatusInvalidArgument
				}
			}
		}
		rooted = append(rooted, "/"+pattern)
	}
	closing, err := decoder.Token()
	if err != nil || closing != json.Delim(']') {
		return nil, StatusInvalidArgument
	}
	if _, err := decoder.Token(); err != io.EOF {
		return nil, StatusInvalidArgument
	}
	if filter.ValidatePatterns(rooted) != nil {
		return nil, StatusInvalidArgument
	}
	return &snapshotSelection{patterns: filter.ParsePatterns(rooted), digest: digest, pendingTag: policy.Tag}, StatusOk
}

// encoding/json replaces unmatched UTF-16 escapes with U+FFFD. Refuse that lossy
// input while retaining actual U+FFFD filenames and correctly paired escapes.
func snapshotSelectionUnicode(input []byte) bool {
	for index := 0; index < len(input); index++ {
		if input[index] != '\\' {
			continue
		}
		index++
		if index >= len(input) {
			return false
		}
		if input[index] != 'u' {
			continue
		}
		if index+4 >= len(input) {
			return false
		}
		unit, err := strconv.ParseUint(string(input[index+1:index+5]), 16, 16)
		if err != nil || unit >= 0xdc00 && unit <= 0xdfff {
			return false
		}
		index += 4
		if unit < 0xd800 || unit > 0xdbff {
			continue
		}
		if index+6 >= len(input) || input[index+1] != '\\' || input[index+2] != 'u' {
			return false
		}
		low, err := strconv.ParseUint(string(input[index+3:index+7]), 16, 16)
		if err != nil || low < 0xdc00 || low > 0xdfff {
			return false
		}
		index += 6
	}
	return true
}

// Match in the held source's relative coordinates, so a root basename that
// contains metacharacters cannot broaden an exclusion into owner subdirectories.
func (selection *snapshotSelection) permits(ctx context.Context, source *rootFS, item string) bool {
	if err := ctx.Err(); err != nil {
		return selection.refuse(err)
	}
	relative, err := source.resolve(item)
	if err == nil && relative == "." {
		return true
	}
	if err != nil {
		return selection.refuse(err)
	}
	// Patterns are rooted positive exclusions. Matching them individually has
	// the same OR semantics while allowing the real operation cancellation to
	// interrupt a large policy. The parser bounds each pattern's recursion/depth.
	path := "/" + filepath.ToSlash(relative)
	for _, pattern := range selection.patterns {
		if err := ctx.Err(); err != nil {
			return selection.refuse(err)
		}
		rejected, err := filter.List([]filter.Pattern{pattern}, path)
		if err != nil {
			return selection.refuse(err)
		}
		if rejected {
			return false
		}
	}
	// The linked archiver cannot use the CLI's --exclude-if-present or
	// --files-from-raw. Check at walk time through the held journal root.
	parts := strings.Split(filepath.ToSlash(relative), "/")
	if selection.pendingTag != "" && len(parts) == 5 && parts[0] == "chronicle" && parts[2] == "photos" {
		return selection.photoMember(source.root, relative)
	}
	return true
}

func (selection *snapshotSelection) refuse(err error) bool {
	selection.mu.Lock()
	if selection.err == nil {
		selection.err = err
	}
	selection.mu.Unlock()
	return false
}

func (selection *snapshotSelection) failure() error {
	selection.mu.Lock()
	defer selection.mu.Unlock()
	return selection.err
}

func (selection *snapshotSelection) photoMember(root *os.Root, relative string) bool {
	tag := selection.pendingTag
	const verdict = "library_photo_result.json"
	name := filepath.Base(relative)
	if name == verdict {
		return true
	}
	marker := filepath.Join(filepath.Dir(relative), verdict)
	meta, err := root.Lstat(marker)
	if os.IsNotExist(err) {
		return true
	}
	if err != nil {
		return selection.refuse(err)
	}
	if !meta.Mode().IsRegular() {
		return selection.refuse(os.ErrInvalid)
	}
	input, err := root.Open(marker)
	if err != nil {
		return selection.refuse(err)
	}
	defer input.Close()
	prefix, err := io.ReadAll(io.LimitReader(input, int64(len(tag))))
	if err != nil {
		return selection.refuse(err)
	}
	if string(prefix) != tag {
		return true
	}
	// Keep independent recordings at mixed coordinates (media.rs).
	recording := name == "audio.jsonl" || name == "screen.jsonl" || strings.HasSuffix(name, "_audio.jsonl") || strings.HasSuffix(name, "_screen.jsonl")
	switch strings.ToLower(filepath.Ext(name)) {
	case ".flac", ".opus", ".ogg", ".m4a", ".mp3", ".wav", ".webm", ".mp4", ".mov":
		recording = true
	}
	if !recording {
		return false
	}
	entry, err := root.Lstat(relative)
	if err != nil {
		return selection.refuse(err)
	}
	return entry.Mode().IsRegular()
}
