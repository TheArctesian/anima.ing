#!/usr/bin/env python3
"""Mint a bucket-scoped Cloudflare R2 session in the protected release job."""

import base64
import hashlib
import hmac
import json
import os
from pathlib import Path
import re
import sys
import time


def jwt_segment(value):
    """Encode a JWT header or claim set without base64 padding."""
    encoded = json.dumps(value, separators=(",", ":")).encode()
    return base64.urlsafe_b64encode(encoded).rstrip(b"=")


def mint(endpoint, key_id, parent, now):
    """Derive a session from the parent key without delegating stable access."""
    endpoint = re.fullmatch(
        r"https://([0-9a-f]{32})(?:\.(?:eu|us|fedramp))?\.r2\.cloudflarestorage\.com/?",
        endpoint,
    )
    if endpoint is None or not key_id or not parent:
        raise SystemExit("Nightly R2 needs the protected parent key and an R2 account endpoint.")
    claims = {
        "sub": endpoint.group(1),
        "iss": key_id,
        "aud": endpoint.group(0).removeprefix("https://").rstrip("/"),
        "iat": now,
        "exp": now + 1200,
        "bucket": "anima-nightlies",
        "scope": "object-read-write",
    }
    message = jwt_segment({"alg": "HS256", "typ": "JWT"}) + b"." + jwt_segment(claims)
    signature = base64.urlsafe_b64encode(hmac.digest(parent.encode(), message, "sha256"))
    jwt = message + b"." + signature.rstrip(b"=")
    return hashlib.sha256(jwt).hexdigest(), base64.b64encode(b"jwt/" + jwt).decode()


def main(folder):
    """Write credentials to new private files. Emit no credential on stdout."""
    os.umask(0o077)
    key_id = os.environ.get("R2_ACCESS_KEY_ID", "")
    secret, session = mint(
        os.environ.get("ANIMA_RELEASES_ENDPOINT", ""),
        key_id,
        os.environ.get("R2_SECRET_ACCESS_KEY", ""),
        int(time.time()),
    )
    for name, value in (("id", key_id), ("secret", secret), ("session", session)):
        with (folder / name).open("x", encoding="ascii") as output:
            output.write(value)


if __name__ == "__main__":
    main(Path(sys.argv[1]))
