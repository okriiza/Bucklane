# Bucklane

[![Latest release](https://img.shields.io/github/v/release/okriiza/Bucklane?label=release)](https://github.com/okriiza/Bucklane/releases/latest)
[![CI](https://github.com/okriiza/Bucklane/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/okriiza/Bucklane/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Platforms](https://img.shields.io/badge/platforms-macOS%20%7C%20Windows%20%7C%20Linux-lightgrey.svg)](#download-and-install)
[![Built with Tauri](https://img.shields.io/badge/built%20with-Tauri%202-24C8DB.svg?logo=tauri&logoColor=white)](https://tauri.app)
[![Downloads](https://img.shields.io/github/downloads/okriiza/Bucklane/total)](https://github.com/okriiza/Bucklane/releases)
[![Support on Trakteer](https://img.shields.io/badge/support-Trakteer-be1e2d.svg)](https://trakteer.id/okriiza)

**A desktop app for managing Amazon S3 and any S3-compatible storage — one window for all your buckets.**

Bucklane lets you browse buckets like folders, upload and download files, and move, rename, or delete objects without touching the command line. It works with Amazon S3, Supabase Storage, MinIO, Cloudflare R2, Wasabi, DigitalOcean Spaces, and any custom S3-compatible endpoint.

If you've used **Cyberduck**, **S3 Browser**, **Transmit**, or a provider's web console to manage buckets, Bucklane covers the same everyday work in one cross-platform app focused only on S3 — see [Alternatives](#alternatives).

It is **local-first**: there is no Bucklane account and no server in between. The app talks to your storage provider directly, and your secret keys stay in your operating system's keychain.

Available for **macOS** (Apple Silicon and Intel), **Windows**, and **Linux**.

![Bucklane overview: connections, pinned buckets, transfer activity](docs/screenshots/overview.png)

---

## Contents

- [Features](#features)
- [Screenshots](#screenshots)
- [Alternatives](#alternatives)
- [Download and install](#download-and-install)
- [Getting started](#getting-started)
- [Connecting to each provider](#connecting-to-each-provider)
- [Using Bucklane](#using-bucklane)
- [Settings](#settings)
- [Privacy and security](#privacy-and-security)
- [Troubleshooting](#troubleshooting)
- [Current limitations](#current-limitations)
- [For developers](#for-developers)
- [Contributing](#contributing)
- [Support the project](#support-the-project)
- [License](#license)

---

## Features

|                                                |                                                                                                                                                                                                                         |
| ---------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Every S3-compatible provider**               | Amazon S3, Supabase Storage, MinIO, Cloudflare R2, Wasabi, DigitalOcean Spaces, or a custom endpoint. Save as many connections as you need.                                                                             |
| **Browse buckets like folders**                | Open folders, go back with the breadcrumb, load large buckets page by page, sort and search, and view any object's size, type, ETag, and metadata.                                                                      |
| **Upload and download in the background**      | Transfer single files or entire folders. Every transfer joins a queue with live progress; cancel or retry at any time. Large files are sent in parallel parts and streamed from disk, so they never fill your memory.   |
| **Drag and drop**                              | Drop files or whole folders from your desktop into Bucklane to upload them with their structure intact, or drag files and folders onto another folder to move them inside the bucket.                                   |
| **Copy or move between buckets and providers** | Copy or move files or whole folders to another bucket, on the same or another connection, for example from Amazon S3 to Cloudflare R2. They run in the transfer queue with progress and keep content type and metadata. |
| **Compare buckets**                            | See what one bucket has that another doesn't, filtered by date, and copy only that. Useful for catching up after switching storage providers.                                                                           |
| **Safe file operations**                       | Rename, copy, and move files. A move deletes the original only after the copy is verified. Replacing an existing file always asks first.                                                                                |
| **Folder delete you can trust**                | Before deleting a folder, Bucklane counts exactly how many objects and bytes will be removed and deletes only those.                                                                                                    |
| **Quick preview**                              | Press Space or double-click to preview images, PDFs, and text or code files without downloading them first.                                                                                                             |
| **Share links and public URLs**                | Create a time-limited download link for any file (15 minutes to 7 days), or copy its public URL, using your own domain or CDN if you set one. Copy an object's key or `s3://` URI just as quickly.                      |
| **Edit metadata**                              | Change Content-Type, Cache-Control, Content-Disposition, and custom metadata without uploading the file again.                                                                                                          |
| **Bookmarks and pinned buckets**               | Open a bucket by name even when your keys can't list buckets, and star the ones you use most so they appear on the Overview.                                                                                            |
| **Overview dashboard**                         | See active transfers, what you uploaded and downloaded today, your connections, pinned buckets, and recent activity at a glance.                                                                                        |
| **Light and dark mode**                        | Follows your system, or pick one in Settings.                                                                                                                                                                           |

---

## Screenshots

<table>
  <tr>
    <td width="50%">
      <img src="docs/screenshots/explorer.png" alt="File explorer with object details" />
      <p align="center"><b>Explorer</b> — browse folders and inspect object details</p>
    </td>
    <td width="50%">
      <img src="docs/screenshots/connection.png" alt="Connection page with bucket list" />
      <p align="center"><b>Connection</b> — buckets, regions, and bookmarks</p>
    </td>
  </tr>
  <tr>
    <td width="50%">
      <img src="docs/screenshots/add-connection.png" alt="Add connection dialog" />
      <p align="center"><b>Add connection</b> — test before you save</p>
    </td>
    <td width="50%">
      <img src="docs/screenshots/settings.png" alt="Settings page" />
      <p align="center"><b>Settings</b> — theme and transfer tuning</p>
    </td>
  </tr>
  <tr>
    <td colspan="2">
      <img src="docs/screenshots/overview-light.png" alt="Overview in light mode" />
      <p align="center"><b>Light mode</b> — follows your system or your choice in Settings</p>
    </td>
  </tr>
</table>

---

## Alternatives

Bucklane is an alternative to these common ways of working with S3 storage:

| Instead of…                                                      | Type                         | Why you might choose Bucklane                                                                                                                  |
| ---------------------------------------------------------------- | ---------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------- |
| **Cyberduck**                                                    | Desktop app (macOS, Windows) | A focused S3-only tool with an overview dashboard, pinned buckets, and safety checks on moves and deletes. Also runs on Linux.                 |
| **S3 Browser**                                                   | Desktop app (Windows)        | The same S3 workflow on macOS and Linux as well as Windows.                                                                                    |
| **Transmit**, **ForkLift**                                       | Desktop apps (macOS)         | Cross-platform, and built only for S3-compatible storage rather than many protocols.                                                           |
| **WinSCP**                                                       | Desktop app (Windows)        | S3-first explorer with bucket bookmarks, multipart transfers, and provider presets.                                                            |
| **AWS Management Console**, **Supabase / Cloudflare dashboards** | Web consoles                 | One app for every provider and account, drag-and-drop transfers that keep running in the background, and no browser session to keep signed in. |
| **AWS CLI**, **s3cmd**, **MinIO Client (`mc`)**, **rclone**      | Command-line tools           | Visual browsing and point-and-click file management without remembering commands or flags.                                                     |

### When another tool is a better fit

- **Scripting, automation, or CI** — use a command-line tool such as the AWS CLI, `mc`, or rclone.
- **Two-way sync or mounting a bucket as a drive** — Bucklane doesn't sync or mount; tools like rclone or Mountain Duck do.
- **Other protocols** (SFTP, FTP, WebDAV, Google Drive…) — Bucklane is S3-only; Cyberduck, WinSCP, or Transmit cover more protocols.
- **Account administration** (IAM policies, lifecycle rules, versioning, replication) — use your provider's console.

---

## Download and install

All installers are on the **[Releases page](https://github.com/okriiza/Bucklane/releases)**. Open the newest release and download the file for your system from the **Assets** list.

| Your computer                            | File to download                    |
| ---------------------------------------- | ----------------------------------- |
| Mac with Apple Silicon (M1, M2, M3, M4…) | `Bucklane_<version>_aarch64.dmg`    |
| Mac with an Intel processor              | `Bucklane_<version>_x64.dmg`        |
| Windows 10 or 11 (64-bit)                | `Bucklane_<version>_x64-setup.exe`  |
| Ubuntu, Debian, Linux Mint               | `Bucklane_<version>_amd64.deb`      |
| Fedora, openSUSE                         | `Bucklane-<version>-1.x86_64.rpm`   |
| Any other Linux                          | `Bucklane_<version>_amd64.AppImage` |

> Not sure which Mac you have? Open the **Apple menu → About This Mac**. "Chip: Apple M…" means Apple Silicon; "Processor: Intel…" means Intel.

> The current builds are **not code-signed yet**, so your system shows a warning the first time you open Bucklane. The steps below include how to get past it.

### macOS

1. Open the downloaded `.dmg`.
2. Drag **Bucklane** into the **Applications** folder.
3. Open Bucklane from Applications or Launchpad.
4. If macOS says the app **"is damaged and can't be opened"** or is from an **unidentified developer**, open **Terminal** and run:
   ```bash
   xattr -cr /Applications/Bucklane.app
   ```
   Then open Bucklane again. You only need to do this once per installed version.
5. The first time you save a connection, macOS may ask whether Bucklane can use your keychain. Choose **Always Allow** so it doesn't ask again.

### Windows

1. Run the downloaded `Bucklane_<version>_x64-setup.exe`.
2. If **Windows protected your PC** (SmartScreen) appears, click **More info → Run anyway**.
3. Follow the installer. Bucklane is added to the Start menu.

Prefer an MSI package (for example, for managed deployment)? Use `Bucklane_<version>_x64_en-US.msi` instead.

### Linux

First make sure a **Secret Service** keyring is available — Bucklane stores secret keys there and can't save connections without it. GNOME-based desktops include **GNOME Keyring**; KDE uses **KWallet**.

**Debian / Ubuntu / Linux Mint**

```bash
sudo apt install ./Bucklane_<version>_amd64.deb
```

**Fedora / openSUSE**

```bash
sudo dnf install ./Bucklane-<version>-1.x86_64.rpm
```

**AppImage (any distribution)**

```bash
chmod +x Bucklane_<version>_amd64.AppImage
./Bucklane_<version>_amd64.AppImage
```

### Updating

From **v0.4.0**, Bucklane updates itself. It checks for a new release when it starts (you can turn this off in Settings), shows **Update to …** in the sidebar when one is available, and installs it from **About → Updates**, where you can read what's in the new version first. After updating, **What's new** shows the changes once; open it again any time from **About**. Updates are signed, and Bucklane refuses any package that fails verification. On Windows the installer closes the app and reopens it; on macOS and Linux, click **Restart now** when the download finishes.

To update manually, or from v0.3.0 and earlier, download the newer installer from the Releases page and install it over the existing app. Your connections, bookmarks, settings, and transfer history are kept either way.

### Uninstalling

- **macOS:** drag Bucklane from Applications to the Trash.
- **Windows:** _Settings → Apps → Installed apps → Bucklane → Uninstall_.
- **Linux:** `sudo apt remove bucklane`, `sudo dnf remove bucklane`, or delete the AppImage.

Uninstalling leaves your local data and keychain entries in place. To remove secrets, delete your connections in Bucklane before uninstalling.

---

## Getting started

1. Open Bucklane and click **Add connection**.
2. Choose your **provider**. Bucklane fills in sensible defaults for it.
3. Enter a **connection name**, the **endpoint** (if your provider needs one), the **region**, your **access key ID**, and your **secret access key**.
4. Click **Test connection**. Bucklane checks that it can reach the storage and that your keys work.
   - If your keys aren't allowed to list all buckets, type a bucket name into **Test bucket** and test again.
5. Click **Save**. The connection appears in the sidebar.
6. Click the connection, then click a bucket to start browsing.

> Your secret access key is saved to the system keychain, never to a file. When editing a connection later, leave the secret field empty to keep the current one.

---

## Connecting to each provider

| Provider                 | Endpoint                                           | Region                                  | Notes                                                                             |
| ------------------------ | -------------------------------------------------- | --------------------------------------- | --------------------------------------------------------------------------------- |
| **Amazon S3**            | Leave empty                                        | Your main region, e.g. `ap-southeast-1` | Buckets in other regions are detected and opened automatically.                   |
| **Supabase Storage**     | `https://<project-ref>.supabase.co/storage/v1/s3`  | Your project's region                   | Use S3 access keys from your Supabase project's Storage settings (S3 connection). |
| **MinIO**                | Your server, e.g. `https://minio.example.com:9000` | `us-east-1` (default)                   | For a local `http://` server, tick **Allow insecure HTTP**.                       |
| **Cloudflare R2**        | `https://<account-id>.r2.cloudflarestorage.com`    | `auto`                                  | Use an R2 API token's access key ID and secret.                                   |
| **Wasabi**               | Leave empty (derived from the region)              | e.g. `us-east-1`, `eu-central-1`        |                                                                                   |
| **DigitalOcean Spaces**  | Leave empty (derived from the region)              | Your datacenter, e.g. `sgp1`, `nyc3`    |                                                                                   |
| **Custom S3-compatible** | Your endpoint URL                                  | As your provider documents              | Tick **Use path-style addressing** if your provider requires it.                  |

**HTTPS is the default.** Plain `http://` endpoints are rejected unless you explicitly tick **Allow insecure HTTP** — use that only for local or trusted networks.

---

## Using Bucklane

### Browsing

- Click a **connection** in the sidebar to see its buckets, then click a **bucket** to open it.
- Click a **folder** to open it. Use the **breadcrumb** or the **↑** button to go back up.
- Click a **file** to see its details: size, content type, caching and download headers, last modified, ETag, storage class, and custom metadata.
- To change those headers, click **Edit metadata** in the details panel or the **⋯** menu. Edit Content-Type, Cache-Control, Content-Disposition, Content-Encoding, Content-Language, or custom fields, then click **Save**. The file isn't uploaded again and its contents stay the same; only its last-modified time changes. This works for files of any size.
- Large folders show their first 100 items right away (adjustable in Settings) and load the rest in the background, up to 10,000 items, so every subfolder ends up on top and sorting and filtering cover the whole folder. Past 10,000, click **Load more** at the bottom.
- Click a **column header** (Name, Size, Last modified) to sort; click again to reverse. Folders stay on top, and the order is remembered.
- Typing in the **search** box filters the items already loaded. Press **Enter** to search the whole folder on the server for names that **start with** your text — S3 only matches the beginning of a name, and the match is case-sensitive.

### Uploading

- Click **Upload → Files…** and choose one or more files, or **Upload → Folder…** to upload a whole folder, **or**
- Drag files or folders from your desktop and drop them anywhere on the window while a folder is open.

Everything goes into the folder you're viewing. Uploaded folders keep their structure — `reports/2026/q3.pdf` arrives as `<current folder>/reports/2026/q3.pdf`. Hidden system files such as `.DS_Store` and `Thumbs.db` are skipped. Progress appears in the **Transfers** panel at the bottom.

### Downloading

- Open the **⋯** menu on a file and choose **Download**, or click the file and use **Download** in the details panel.
- To download a whole folder, open its **⋯** menu and choose **Download folder**. The folder and its subfolders are recreated in the location you choose.
- To download several files or folders, tick their checkboxes and click **Download** in the selection bar.

You'll be asked where to save. A download is written to a temporary file first and only appears under its real name once it's complete.

### When a file already exists

If a file with the same name already exists at the destination, Bucklane asks what to do:

- **Skip** — leave the existing file alone.
- **Keep both** — save the new one as `name (1).ext`.
- **Replace** — overwrite the existing file.

Nothing is ever overwritten without your confirmation.

### Renaming, copying, and moving

- Open the **⋯** menu on a file or folder and choose **Rename**, **Copy**, or **Move**. You can also press **F2** to rename.
- To move files into a folder, **drag** them onto that folder or onto a folder in the breadcrumb. Tick several files first to move them together.
- For a folder, **Move** and **Copy** ask which folder to put it in (leave it empty for the bucket root); the folder keeps its name there. **Drag a folder** onto another folder or a breadcrumb to do the same.
- For a folder, Bucklane first counts everything inside and shows how many objects will be processed and whether any already exist at the destination. You can skip or replace those. While it runs you see the progress and can **Stop** at any time.
- S3 has no real folders, so a folder rename or move copies every object to the new path and then deletes the original. Each original is deleted only after its copy is verified; if anything looks wrong, the original is kept and listed.

### Copying or moving to another bucket or provider

- Open the **⋯** menu on a file or folder and choose **Copy to another bucket…** or **Move to another bucket…**, or tick several items and click **Copy or move to…**. You can switch between copy and move in the dialog.
- Pick the destination **connection** and **bucket** (or type a bucket name your keys can't list), and optionally a **folder**. A copied folder keeps its name and structure inside that folder.
- If objects already exist at the destination, you choose to skip, keep both, or replace them.
- Each file shows up in **Transfers** with its progress; pause, cancel, or retry it there. Within one connection the provider copies it directly, so nothing passes through your computer. Between connections it's streamed through your computer, from the source straight to the destination, and nothing is saved to disk.
- **Copy** never changes the originals. **Move** deletes each original only after its copy is verified, and only if the original didn't change in the meantime. Otherwise the original is kept and the transfer shows why, in amber.
- Content type, caching and download headers, and custom metadata are copied. Storage class, permissions (ACLs), and encryption settings are not; the destination's defaults apply.

### Comparing buckets and catching up after a migration

Use this when you switched from one storage to another and files kept arriving at the old one.

1. Click **Compare** in the sidebar, or open the old bucket or folder and click **Compare with…**.
2. Choose the old storage under **Copy from** and the new one under **Copy to**. Leave **Folder** empty to compare whole buckets.
3. Set **Changed since** to the day you switched. Leave **Until** empty to include everything up to now. Dates are the last-modified dates at the source, in your computer's time zone, and both days are included.
4. Click **Compare**. This only lists both sides; nothing is changed. The result is grouped:
   - **Missing** — only the source has it. Selected for you.
   - **Changed at the source** — the destination has an older version. Selected for you.
   - **Newer at the destination** — the contents differ, but the destination was written last, for example by your app after the switch. Not selected, because copying would put the older version back.
5. Click **Copy to destination**. If anything will be replaced, Bucklane asks first. The copies run in **Transfers**; when they finish, click **Compare again** to check that nothing is left.

When you click **Copy to destination**, objects that changed there since the comparison are left alone. Objects deleted at the source are not deleted at the destination.

### Previewing files

- Select a file and press **Space**, double-click it, or choose **Preview** from the **⋯** menu or the details panel.
- **Images** (PNG, JPG, GIF, WebP, SVG, AVIF, BMP, ICO) up to 15 MB and **PDFs** up to 25 MB open in full.
- **Text and code** (TXT, Markdown, JSON, CSV, logs, YAML, XML, SQL, and more) show the first 512 KB, so even huge log files open instantly. JSON is formatted automatically.
- Other file types, or files over the limits, can be downloaded from the same window.

### Sharing files

- Open the **⋯** menu on a file and choose **Share link…**, or click the file and use **Share** in the details panel.
- Pick how long the link should work (15 minutes, 1 hour, 1 day, or 7 days) and click **Create link**. The link is copied to your clipboard.
- Anyone with the link can download the file until it expires. Bucklane doesn't keep a list of created links; to cut off a link early, rotate the connection's access key.
- For files anyone may read, choose **Copy public URL** from the **⋯** menu, or the **Public URL** tab in the share dialog. A public URL never expires and opens only if the file is public (bucket policy, public ACL, or a public domain); Bucklane doesn't check that for you.
- If the bucket is served from a custom domain or CDN (CloudFront, Cloudflare R2's r2.dev or custom domain, your own domain), enter it under **Custom domain or CDN** in the **Public URL** tab. Every public URL for that bucket then uses it. Cloudflare R2 needs this, because its S3 endpoint doesn't serve public files.
- To copy where an object lives, use **Copy key** or **Copy S3 URI** (`s3://bucket/key`) from the **⋯** menu. These work for folders too.

### Creating folders

Click **New folder** in the toolbar.

### Deleting

- Tick one or more files or folders and click **Delete**, or use the **⋯** menu, or press the **Delete** key.
- For folders, Bucklane first counts everything inside and shows you the number of objects and total size before you confirm.
- If some objects can't be deleted (for example, because of permissions), Bucklane lists exactly which ones failed.

### Bookmarks and pinned buckets

- If your keys can't list buckets, type a bucket name into **Open a bucket by name** on the connection page.
- Click the **☆** next to any bucket to bookmark it. Bookmarked buckets also appear under **Pinned buckets** on the Overview.

### Transfers

The **Transfers** panel shows every upload and download with its progress, speed, time remaining, and status. Click the folder icon on a finished transfer to show the file in Finder or File Explorer. You can **cancel** a running or queued transfer, **retry** a failed one, start a canceled one again (**Download again** / **Upload again**), and **clear finished** ones from the list. Any transfer can also be **paused** (⏸) and resumed later; a paused transfer keeps what it has done and stays in the list when you clear finished transfers.

Transfers **resume**. If a transfer is cut off (the connection drops, Bucklane is closed, or the computer shuts down), its row shows **Can resume from …** and a ▶ **Resume** button that continues from where it stopped instead of starting over. A download makes its progress safe on disk every few seconds, so at most the last few seconds are downloaded again. A large upload, copy, or move keeps every part the provider already stored and sends only the rest. If the source changed in the meantime (the file on the server, or the local file you are uploading), it starts over so old and new data are never mixed. Files below the multipart threshold (64 MB by default) are sent in one request and start over. Turn on **Resume interrupted transfers automatically** in Settings to continue them as soon as Bucklane starts. The panel opens on its own when a transfer starts and tucks itself away when everything finishes successfully.

### Keyboard shortcuts

| Key      | Action                                          |
| -------- | ----------------------------------------------- |
| `Enter`  | Open a folder, or show a file's details         |
| `Space`  | Preview the focused file                        |
| `F2`     | Rename the focused file                         |
| `Delete` | Delete the focused item (asks for confirmation) |
| `Esc`    | Cancel a drag in progress                       |

---

## Settings

Open **Settings** in the sidebar.

| Setting                                    | Default      | What it does                                                                   |
| ------------------------------------------ | ------------ | ------------------------------------------------------------------------------ |
| Theme                                      | Match system | Light, dark, or follow your system.                                            |
| Concurrent transfers                       | 3            | How many uploads and downloads run at the same time (1–10).                    |
| Multipart threshold                        | 64 MB        | Files this size or larger are uploaded in parts (5–5120 MB).                   |
| Part size                                  | 16 MB        | Size of each part; raised automatically for very large files (5–5120 MB).      |
| Items per page                             | 100          | How many items appear first when a folder opens (50–1000).                     |
| Resume interrupted transfers automatically | Off          | Continue cut-off transfers when Bucklane starts instead of waiting for Resume. |
| Check for updates on startup               | On           | Asks GitHub once per launch whether a newer release exists.                    |

**Reset to defaults** restores all settings without affecting your connections.

---

## Privacy and security

**Stored on your computer:**

- Connection settings and access key IDs
- Bucket bookmarks
- Transfer history (until you clear it)
- Your preferences
- Diagnostic logs for the last 7 days, without secrets

**Never stored in a file or sent anywhere else:**

- Your secret access keys — they live only in the system keychain (macOS Keychain, Windows Credential Manager, or Linux Secret Service)
- Your files, except where you choose to upload or download them
- Usage data or crash reports — Bucklane has no telemetry

The only request Bucklane makes on its own is the update check: one download of `latest.json` from GitHub Releases when the app starts. It sends nothing about you, your connections, or your files, and you can turn it off in Settings.

Deleting a connection removes its secret from the keychain. Buckets and files on your storage provider are never affected by removing a connection.

---

## Troubleshooting

Still stuck? Open **About → Report a problem**: **Copy diagnostics** gives a summary to paste into a bug report (no connection names, endpoints, buckets, files, or keys), and **Open logs folder** shows the log files.

| Message or problem                                                            | What to do                                                                                                                                                                     |
| ----------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| _"This storage doesn't recognize the access key ID."_                         | The access key ID is wrong or was copied incompletely. Edit the connection and paste it again.                                                                                 |
| _"The request signature was rejected."_                                       | Usually the secret access key is wrong, the **region** doesn't match the server (self-hosted Supabase defaults to `stub`), or a reverse proxy changes the Host header or path. |
| _"Your computer's clock is too far off…"_                                     | Turn on automatic date and time in your system settings, then try again.                                                                                                       |
| _"The access key ID or secret access key is incorrect."_                      | Re-enter the keys. Edit the connection and paste the secret again.                                                                                                             |
| _"The credentials were accepted but cannot list buckets."_                    | Your keys work but aren't allowed to list buckets. Add the bucket by name on the connection page, or enter it as **Test bucket**.                                              |
| _"The region or endpoint does not match this storage account."_               | Check the region and endpoint for your provider (see the table above).                                                                                                         |
| _"HTTP endpoints are insecure…"_                                              | Use an `https://` endpoint, or tick **Allow insecure HTTP** for a local server.                                                                                                |
| _"Could not reach the storage endpoint."_                                     | Check your internet connection, VPN, firewall, and the endpoint URL.                                                                                                           |
| _"The system credential store is unavailable."_ (Linux)                       | Install and unlock GNOME Keyring or KWallet, then try again.                                                                                                                   |
| A transfer failed with _"Bucklane was closed before this transfer finished."_ | The app was closed while it was running. Click **retry** to start it again.                                                                                                    |
| macOS says the app "is damaged"                                               | See the [macOS install steps](#macos).                                                                                                                                         |

---

## Current limitations

- A single folder rename, copy, or move is limited to **10,000** objects, and so is a folder copy or move to another bucket.
- A single folder upload or download is limited to **10,000** files. Empty folders aren't uploaded.
- Copying or moving to a bucket on **another connection** streams every file through your computer, so it's limited by your connection speed. (Within one connection the provider copies directly; if it can't, Bucklane falls back to streaming.)
- A comparison shows and copies at most **10,000** differences at a time; copy those and compare again for the rest. S3 can't filter by date, so the whole source bucket or folder is listed even for a short date range.
- A comparison uses size, ETag, and date, not the contents. Objects uploaded in parts count as the same when their sizes match and the source isn't newer. Objects encrypted with KMS keys can show up as **Newer at the destination** even after a correct copy, because their ETags always differ.
- A single folder delete is limited to **100,000** objects.
- Uploads, copies, and moves below the multipart threshold (64 MB by default) start over when resumed; larger ones continue from the parts already stored. A paused or failed upload keeps its stored parts on the provider until it is resumed, canceled, or cleared from the list.
- Installers aren't code-signed yet (see [Download and install](#download-and-install)).
- PDF preview isn't available on Linux (the system web view has no PDF viewer); download the file instead.
- The interface is in English.

---

## For developers

Product and technical design: [docs/prd.md](docs/prd.md), [docs/tsd.md](docs/tsd.md), and [docs/database_design.md](docs/database_design.md).

### Prerequisites

- Node.js 22+ and pnpm
- Rust (stable, via rustup)
- Platform dependencies from the [Tauri prerequisites guide](https://v2.tauri.app/start/prerequisites/)
- Linux: a Secret Service provider (GNOME Keyring or KWallet)

### Run the app

```bash
pnpm install
pnpm tauri dev
```

TypeScript IPC bindings (`src/services/tauri/bindings.ts`) are generated from Rust on every debug run and by `cargo test`. Commit the regenerated file; CI fails if it is out of date.

### Checks

```bash
pnpm lint && pnpm format:check && pnpm typecheck && pnpm test && pnpm build
cd src-tauri && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
```

### S3 integration tests

The Rust suite includes tests against a real S3-compatible server. They're skipped unless `BUCKLANE_S3_TEST_ENDPOINT` is set:

```bash
docker compose up -d s3
BUCKLANE_S3_TEST_ENDPOINT=http://localhost:9100 cargo test --manifest-path src-tauri/Cargo.toml
docker compose down
```

### Updating the screenshots

The images in `docs/screenshots/` are generated from the running dev server in a demo mode with sample data (`?demo`, development builds only). With a Chromium-based browser installed (Chrome, Chromium, Edge, or Brave):

```bash
pnpm dev            # in one terminal
pnpm screenshots    # in another
```

Set `CHROME_PATH` if the browser isn't found automatically. `pnpm social` then renders the social media banners in `docs/social/` from `docs/social/banner.html`. Shots and their sample data live in `scripts/screenshots.mjs` and `src/demo/demoIpc.ts`.

### Releasing

Push a version tag (for example `v0.1.0`) to build macOS, Windows, and Linux installers into a draft GitHub release. See [docs/releasing.md](docs/releasing.md).

---

## Contributing

Bug reports and pull requests are welcome. See [CONTRIBUTING.md](CONTRIBUTING.md), and [docs/](docs/README.md) for the design documents. Please report security problems privately as described in [SECURITY.md](SECURITY.md). Release notes are in [CHANGELOG.md](CHANGELOG.md).

## Support the project

Bucklane is free and open source, and it will stay that way. If it saves you time, you can support its development on **[Trakteer](https://trakteer.id/okriiza)** (local payment methods such as QRIS, e-wallets, and bank transfer). Support pays for new features and for code-signing certificates, so the app can open on macOS and Windows without security warnings.

You can also open **Support Bucklane** in the app's sidebar or on the About page.

### Supporters

Thank you to everyone who supports Bucklane! Supporters who choose the _Supporter_ reward on Trakteer are listed here.

_Be the first!_

## License

Bucklane is released under the [MIT License](LICENSE).

Provider names and logos are trademarks of their owners and are shown only to identify which service a connection uses; Bucklane isn't affiliated with or endorsed by them. Logos come from [Simple Icons](https://simpleicons.org); Amazon S3 is shown as a generic bucket.
