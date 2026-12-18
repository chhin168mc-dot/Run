# NokorLauncher Online Update API

This service is designed for a Wispbyte Python server. It stores **release metadata** in a local SQLite database and APK / differential patch objects in a **private Backblaze B2 bucket**.

> B2 is object storage, not a relational database. Keep the small version index in SQLite (or move it to Wispbyte PostgreSQL later); keep APK and patch binaries in B2. Never put B2 application keys in the Android APK.

## What is included

- `GET /health`
- `GET /api/v1/update/check?package_name=vvc.nokorlauncher.mc&abi=arm64-v8a&version_code=15&sha256=<installed-apk-sha256>`
- `POST /api/v1/admin/releases` (protected by `X-Admin-Token`)
- Full APK uploads to B2.
- A BSDIFF patch is generated from the previous APK for the same package and ABI. It is published only when it is at least 15% smaller than the full APK.
- The check endpoint returns a short-lived signed B2 URL for the full APK and, only when the installed version matches the patch base, a signed delta URL.

The current API implementation creates and advertises BSDIFF patches. The Android client must apply the patch to a verified copy of its currently installed APK, verify the resulting APK SHA-256, and then pass the reconstructed APK to the existing Android installer flow. Until that client-side patch support is built and tested, clients must use the `release.full` URL. **Do not treat a patch file itself as an installable APK.**

## Deploy on Wispbyte

1. Create a Python server in the Wispbyte client panel.
2. Upload this folder's contents.
3. Set startup command to `python app.py` (or `uvicorn app:app --host 0.0.0.0 --port $PORT`).
4. Install dependencies from `requirements.txt`.
5. Set the environment variables from `.env.example` in **Startup → Environment**.
6. Create a private B2 bucket and a bucket-restricted application key with read/write access to that bucket. Copy the bucket's exact S3 endpoint and region.
7. Generate a long random `UPDATE_ADMIN_TOKEN`. Keep it only in Wispbyte's environment variables and your private release-publishing machine.

Wispbyte free servers need a panel login at least once every two weeks and are stopped after that inactivity window; for an always-reachable production update API, monitor the server and account for that hosting policy.

## Publish an APK

Use multipart form data:

```sh
curl -X POST "https://YOUR-WISPBYTE-HOST/api/v1/admin/releases" \
  -H "X-Admin-Token: $UPDATE_ADMIN_TOKEN" \
  -F "version=0.9.1" \
  -F "version_code=16" \
  -F "abi=arm64-v8a" \
  -F "package_name=vvc.nokorlauncher.mc" \
  -F "notes=Bug fixes and improvements" \
  -F "file=@NokorLauncher.apk"
```

Publish each ABI as a separate record. The version code must be higher than the version code installed on users' phones.

## Response behavior

- No update: `{ "ok": true, "available": false }`
- Update: `release.full` always exists; `release.delta` is null unless a compatible patch exists for the exact installed base version and SHA-256.
- Presigned download URLs expire after `DOWNLOAD_URL_TTL` seconds. The app should call the check endpoint again if a link expires.

## Important Android signing requirement

Every APK update must be signed with the **same Android signing certificate** as the installed app and have a higher `versionCode`. The repository's Android workflow uses a throwaway key if `NOKOR_DEBUG_KEYSTORE_BASE64` is absent. Set a persistent key in GitHub Actions secrets before distributing updates; otherwise Android will reject updates signed with a different key. Never rotate or publish the private keystore.

## Health check

Open `https://YOUR-WISPBYTE-HOST/health`. A healthy response is:

```json
{"ok":true,"service":"nokorlauncher-update-api","api_version":1}
```
