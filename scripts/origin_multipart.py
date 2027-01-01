# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (c) 2026 sol pbc

"""Parallel S3 uploads. Keep R2's seven-day incomplete-upload expiry for killed runs."""

import hashlib
import json
import subprocess
import sys
import tempfile
from collections import deque
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

THRESHOLD = 300 * 1024 * 1024
PART = 32 * 1024 * 1024
WORKERS = 4


def upload(run, bucket, key, path, content_type, cache, condition, expected_sha=None):
    """The condition belongs on completion, the only operation exposing bytes."""
    common = ("--bucket", bucket, "--key", key, "--output", "json")
    size = path.stat().st_size
    if expected_sha is None:
        with path.open("rb") as source:
            expected_sha = hashlib.file_digest(source, "sha256").hexdigest()
    created = run("create-multipart-upload", *common, "--content-type", content_type,
                  "--cache-control", cache)
    upload_id = json.loads(created.stdout)["UploadId"]
    if not isinstance(upload_id, str) or not upload_id.strip():
        raise ValueError("missing multipart upload ID")
    args = (*common, "--upload-id", upload_id)

    def send(number, data):
        with tempfile.NamedTemporaryFile() as body:
            body.write(data)
            body.flush()
            result = run("upload-part", *args, "--part-number", str(number),
                         "--body", body.name)
        etag = json.loads(result.stdout)["ETag"]
        if not isinstance(etag, str) or not etag.strip():
            raise ValueError("missing part ETag")
        return {"PartNumber": number, "ETag": etag}

    try:
        digest = hashlib.sha256()
        parts = []
        pending = deque()
        with path.open("rb") as source, ThreadPoolExecutor(WORKERS) as pool:
            for number, offset in enumerate(range(0, size, PART), 1):
                data = source.read(min(PART, size - offset))
                if len(data) != min(PART, size - offset):
                    raise ValueError("source shortened during upload")
                digest.update(data)
                pending.append(pool.submit(send, number, data))
                if len(pending) == WORKERS:
                    parts.append(pending.popleft().result())
            parts.extend(f.result() for f in pending)
            if source.read(1) or digest.hexdigest() != expected_sha:
                raise ValueError("source differs from admitted bytes")
        result = run("complete-multipart-upload", *args, "--multipart-upload",
                     json.dumps({"Parts": parts}), *condition)
        receipt = json.loads(result.stdout)
        etag = receipt.get("ETag")
        if not isinstance(etag, str) or not etag.strip() or "Error" in receipt:
            raise ValueError("unconfirmed completion, rerun with identical files")
        return receipt
    except BaseException:
        # The executor has joined every writer. An ambiguous completion is
        # reconciled by the publisher's ordinary read on an exact rerun.
        try:
            run("abort-multipart-upload", *args)
        except (Exception, SystemExit):
            print(f"{key}: abort unconfirmed, check origin before retrying", file=sys.stderr)
        raise


if __name__ == "__main__":
    endpoint, bucket, key, path, content_type, cache, *condition = sys.argv[1:]

    def aws(*args):
        return subprocess.run(
            ["aws", "s3api", *args, "--endpoint-url", endpoint, "--region", "auto"],
            check=True, stdout=subprocess.PIPE, text=True, timeout=1800,
        )

    upload(aws, bucket, key, Path(path), content_type, cache, condition)
