"""NokorLauncher update API for Wispbyte + Backblaze B2.

Public:
  GET /health
  GET /api/v1/update/check?package_name=vvc.nokorlauncher.mc&abi=arm64-v8a&version_code=15&sha256=<installed-apk-sha256>

Admin:
  POST /api/v1/admin/releases (multipart: version, version_code, abi, file, notes?)
  Header: X-Admin-Token: <UPDATE_ADMIN_TOKEN>

The SQLite database stores release metadata only. APK and bsdiff files live in B2.
"""
from __future__ import annotations

import hashlib
import os
import re
import sqlite3
import tempfile
from contextlib import closing
from pathlib import Path
from typing import Optional

import boto3
import bsdiff4
from botocore.config import Config
from fastapi import FastAPI, File, Form, Header, HTTPException, UploadFile
from fastapi.responses import JSONResponse

APP_DIR = Path(__file__).resolve().parent
DB_PATH = Path(os.getenv("DATABASE_PATH", str(APP_DIR / "data" / "updates.sqlite3")))
ADMIN_TOKEN = os.getenv("UPDATE_ADMIN_TOKEN", "")
URL_TTL = max(60, min(int(os.getenv("DOWNLOAD_URL_TTL", "3600")), 604800))
PACKAGE_DEFAULT = "vvc.nokorlauncher.mc"
MAX_APK_BYTES = 700 * 1024 * 1024
VERSION_RE = re.compile(r"^[A-Za-z0-9._+-]{1,80}$")
ABI_RE = re.compile(r"^(arm64-v8a|armeabi-v7a|x86|x86_64)$")

app = FastAPI(title="NokorLauncher Update API", version="1.0.0")


def db():
    DB_PATH.parent.mkdir(parents=True, exist_ok=True)
    conn = sqlite3.connect(DB_PATH)
    conn.row_factory = sqlite3.Row
    conn.execute("""
        CREATE TABLE IF NOT EXISTS releases (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            package_name TEXT NOT NULL,
            abi TEXT NOT NULL,
            version TEXT NOT NULL,
            version_code INTEGER NOT NULL,
            notes TEXT NOT NULL DEFAULT '',
            apk_key TEXT NOT NULL,
            apk_sha256 TEXT NOT NULL,
            apk_size INTEGER NOT NULL,
            delta_from_code INTEGER,
            delta_from_sha256 TEXT,
            delta_key TEXT,
            delta_sha256 TEXT,
            delta_size INTEGER,
            created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
            UNIQUE(package_name, abi, version_code)
        )
    """)
    conn.commit()
    return conn


def storage():
    required = ["B2_ENDPOINT_URL", "B2_REGION", "B2_BUCKET", "B2_KEY_ID", "B2_APPLICATION_KEY"]
    missing = [name for name in required if not os.getenv(name)]
    if missing:
        raise HTTPException(503, "B2 storage is not configured: " + ", ".join(missing))
    return boto3.client(
        "s3",
        endpoint_url=os.environ["B2_ENDPOINT_URL"],
        region_name=os.environ["B2_REGION"],
        aws_access_key_id=os.environ["B2_KEY_ID"],
        aws_secret_access_key=os.environ["B2_APPLICATION_KEY"],
        config=Config(signature_version="s3v4"),
    )


def sha256_file(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(block)
    return digest.hexdigest()


def signed_url(client, key: str) -> str:
    return client.generate_presigned_url(
        "get_object",
        Params={"Bucket": os.environ["B2_BUCKET"], "Key": key},
        ExpiresIn=URL_TTL,
    )


def require_admin(token: Optional[str]):
    if not ADMIN_TOKEN:
        raise HTTPException(503, "UPDATE_ADMIN_TOKEN is not configured")
    if not token or not __import__("hmac").compare_digest(token, ADMIN_TOKEN):
        raise HTTPException(401, "Invalid admin token")


@app.get("/health")
def health():
    try:
        with closing(db()) as conn:
            conn.execute("SELECT 1").fetchone()
        return {"ok": True, "service": "nokorlauncher-update-api", "api_version": 1}
    except sqlite3.Error:
        raise HTTPException(503, "Database unavailable")


@app.get("/api/v1/update/check")
def check_update(
    package_name: str = PACKAGE_DEFAULT,
    abi: str = "arm64-v8a",
    version_code: int = 0,
    sha256: str = "",
):
    if not ABI_RE.fullmatch(abi):
        raise HTTPException(400, "Unsupported ABI")
    if not re.fullmatch(r"[A-Za-z0-9_.]{3,180}", package_name):
        raise HTTPException(400, "Invalid package name")
    with closing(db()) as conn:
        latest = conn.execute(
            """SELECT * FROM releases WHERE package_name=? AND abi=?
               ORDER BY version_code DESC LIMIT 1""",
            (package_name, abi),
        ).fetchone()
        if latest is None or latest["version_code"] <= version_code:
            return {"ok": True, "available": False}
        previous = conn.execute(
            """SELECT * FROM releases WHERE package_name=? AND abi=? AND version_code=?
               LIMIT 1""",
            (package_name, abi, version_code),
        ).fetchone() if version_code > 0 else None

    client = storage()
    full = {
        "url": signed_url(client, latest["apk_key"]),
        "size": latest["apk_size"],
        "sha256": latest["apk_sha256"],
    }
    delta = None
    if (
        previous is not None
        and latest["delta_key"]
        and latest["delta_from_code"] == version_code
        and latest["delta_from_sha256"] == previous["apk_sha256"]
        and (not sha256 or sha256.lower() == previous["apk_sha256"])
    ):
        delta = {
            "algorithm": "bsdiff",
            "from_version_code": version_code,
            "from_sha256": latest["delta_from_sha256"],
            "url": signed_url(client, latest["delta_key"]),
            "size": latest["delta_size"],
            "sha256": latest["delta_sha256"],
        }
    return {
        "ok": True,
        "available": True,
        "release": {
            "version": latest["version"],
            "version_code": latest["version_code"],
            "notes": latest["notes"],
            "full": full,
            "delta": delta,
        },
    }


@app.post("/api/v1/admin/releases")
async def publish_release(
    version: str = Form(...),
    version_code: int = Form(...),
    abi: str = Form("arm64-v8a"),
    package_name: str = Form(PACKAGE_DEFAULT),
    notes: str = Form(""),
    file: UploadFile = File(...),
    x_admin_token: Optional[str] = Header(default=None),
):
    require_admin(x_admin_token)
    if not VERSION_RE.fullmatch(version) or version_code < 1:
        raise HTTPException(400, "Invalid version or version_code")
    if not ABI_RE.fullmatch(abi):
        raise HTTPException(400, "Unsupported ABI")
    if not re.fullmatch(r"[A-Za-z0-9_.]{3,180}", package_name):
        raise HTTPException(400, "Invalid package name")
    if not file.filename or not file.filename.lower().endswith(".apk"):
        raise HTTPException(400, "Upload an .apk file")

    client = storage()
    with closing(db()) as conn:
        exists = conn.execute(
            "SELECT id FROM releases WHERE package_name=? AND abi=? AND version_code=?",
            (package_name, abi, version_code),
        ).fetchone()
        if exists:
            raise HTTPException(409, "This version_code is already published")

        newest = conn.execute(
            """SELECT version_code FROM releases WHERE package_name=? AND abi=?
               ORDER BY version_code DESC LIMIT 1""",
            (package_name, abi),
        ).fetchone()
        if newest is not None and version_code <= newest["version_code"]:
            raise HTTPException(409, "version_code must be higher than the latest published release")
        previous = conn.execute(
            """SELECT * FROM releases WHERE package_name=? AND abi=? AND version_code<?
               ORDER BY version_code DESC LIMIT 1""",
            (package_name, abi, version_code),
        ).fetchone()

        with tempfile.TemporaryDirectory(prefix="nokor-update-") as temp:
            root = Path(temp)
            apk_path = root / "release.apk"
            size = 0
            digest = hashlib.sha256()
            with apk_path.open("wb") as out:
                while True:
                    chunk = await file.read(1024 * 1024)
                    if not chunk:
                        break
                    size += len(chunk)
                    if size > MAX_APK_BYTES:
                        raise HTTPException(413, "APK exceeds the 700 MiB upload limit")
                    digest.update(chunk)
                    out.write(chunk)
            if size == 0:
                raise HTTPException(400, "Empty APK")
            apk_hash = digest.hexdigest()
            prefix = f"releases/{package_name}/{abi}/{version_code}"
            apk_key = f"{prefix}/NokorLauncher-{version}.apk"
            client.upload_file(str(apk_path), os.environ["B2_BUCKET"], apk_key,
                               ExtraArgs={"ContentType": "application/vnd.android.package-archive"})

            delta_from_code = delta_from_sha = delta_key = delta_hash = None
            delta_size = None
            if previous is not None:
                old_path = root / "previous.apk"
                patch_path = root / "update.bsdiff"
                try:
                    client.download_file(os.environ["B2_BUCKET"], previous["apk_key"], str(old_path))
                    bsdiff4.file_diff(str(old_path), str(apk_path), str(patch_path))
                    patch_size = patch_path.stat().st_size
                    # Keep a patch only when it saves at least 15%; otherwise the client gets full APK.
                    if patch_size < size * 0.85:
                        delta_key = f"{prefix}/from-{previous['version_code']}.bsdiff"
                        client.upload_file(str(patch_path), os.environ["B2_BUCKET"], delta_key,
                                           ExtraArgs={"ContentType": "application/octet-stream"})
                        delta_from_code = previous["version_code"]
                        delta_from_sha = previous["apk_sha256"]
                        delta_hash = sha256_file(patch_path)
                        delta_size = patch_size
                except Exception as exc:
                    # A release must still publish if delta generation fails; full APK remains available.
                    print(f"delta generation skipped: {exc}", flush=True)

            conn.execute(
                """INSERT INTO releases
                   (package_name, abi, version, version_code, notes, apk_key, apk_sha256, apk_size,
                    delta_from_code, delta_from_sha256, delta_key, delta_sha256, delta_size)
                   VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)""",
                (package_name, abi, version, version_code, notes[:12000], apk_key, apk_hash, size,
                 delta_from_code, delta_from_sha, delta_key, delta_hash, delta_size),
            )
            conn.commit()

    return {
        "ok": True,
        "version": version,
        "version_code": version_code,
        "abi": abi,
        "apk_size": size,
        "apk_sha256": apk_hash,
        "delta_created": bool(delta_key),
        "delta_size": delta_size,
    }


if __name__ == "__main__":
    import uvicorn
    uvicorn.run(app, host=os.getenv("HOST", "0.0.0.0"), port=int(os.getenv("PORT", "8080")))
