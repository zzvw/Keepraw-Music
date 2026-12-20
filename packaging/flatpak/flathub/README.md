# Flathub submission

The files Flathub needs, kept in the Keepraw Music repository so they change with the code. Nothing here is built by CI, and nothing is sent to Flathub automatically. Background and the rules behind each step: [`docs/RELEASING.md`, "Flathub"](../../../docs/RELEASING.md#flathub).

| File                              | Goes to the Flathub repository as                                                                   |
| --------------------------------- | --------------------------------------------------------------------------------------------------- |
| `com.keepraw.music.yaml`      | `com.keepraw.music.yaml`, with `commit` filled in                                               |
| `flathub.json`                    | `flathub.json` (x86_64 only: Keepraw Music has never been built for aarch64 Linux)                       |
| `../generated/cargo-sources.json` | `cargo-sources.json`, taken **at the tag**                                                          |
| `../generated/node-sources.json`  | `node-sources.json`, taken **at the tag**                                                           |
| (none)                            | `shared-modules`, the [flathub/shared-modules](https://github.com/flathub/shared-modules) submodule |

The manifest is [`../com.keepraw.music.yaml`](../com.keepraw.music.yaml) with its sources changed and nothing else: the repository at a tag instead of the working tree, and the two generated lists read from the root of the Flathub repository. A change to one is made to the other in the same commit.

## Before the tag

These land in the release commit, since Flathub builds what the tag points to:

1. **The release entry.** Add `<release version="2.0.0" date="YYYY-MM-DD">` at the top of `<releases>` in [`../com.keepraw.music.metainfo.xml`](../com.keepraw.music.metainfo.xml), in the release-please PR, dated the day it merges. release-please does not touch this file, and Flathub shows the newest entry as the app's version.
2. **Fresh generated sources.** `python3 packaging/flatpak/check-sources.py` must pass on the release commit. If `Cargo.lock` or `package.json` moved since the last refresh, run the `flatpak-sources-refresh` workflow and merge its PR first. That workflow only refreshes `main`: for a release cut from a maintenance branch (`release/**`), run `packaging/flatpak/generate-sources.sh` on that branch instead, check the result with `check-sources.py` and commit it there.

## Filling in `commit`

`commit` is the commit the tag points to; flatpak-builder refuses the build when the two disagree. Once `v2.0.0` exists, in the Flathub checkout, with `W` a Keepraw Music clone:

```bash
W=/path/to/Keepraw Music
git -C "$W" fetch --tags origin
sha=$(git -C "$W" rev-parse --verify 'v2.0.0^{commit}') &&
  sed -i "s/^\( *commit: \).*/\1\"$sha\"/" com.keepraw.music.yaml
grep -n -A3 'type: git' com.keepraw.music.yaml   # 40 hex digits, not 000…
```

Keep the quotes: a hash made only of digits would otherwise be read as a number.

## First submission

1. Fork and branch, from `new-pr` (not `master`):

   ```bash
   gh repo fork --clone flathub/flathub && cd flathub
   git checkout --track origin/new-pr
   git checkout -b add-keepraw-music new-pr
   ```

2. Copy the files, from the tag:

   ```bash
   W=/path/to/Keepraw Music
   git -C "$W" fetch --tags origin &&
     git -C "$W" show v2.0.0:packaging/flatpak/flathub/com.keepraw.music.yaml > com.keepraw.music.yaml &&
     git -C "$W" show v2.0.0:packaging/flatpak/flathub/flathub.json > flathub.json &&
     git -C "$W" show v2.0.0:packaging/flatpak/generated/cargo-sources.json > cargo-sources.json &&
     git -C "$W" show v2.0.0:packaging/flatpak/generated/node-sources.json > node-sources.json &&
     git submodule add https://github.com/flathub/shared-modules.git shared-modules
   ```

   The tags are fetched first and the chain stops at the first copy that fails. A failed copy still leaves its file behind, empty, since the shell creates it before `git show` runs: if the chain stopped, delete the files it left and start the step again. Then fill in `commit` as above.

3. Build and lint it the way Flathub does (network off once the sources are downloaded; about a quarter of an hour on 8 cores, eight minutes of it in cargo):

   ```bash
   flatpak install --user -y flathub org.flatpak.Builder
   flatpak run --command=flathub-build org.flatpak.Builder --install com.keepraw.music.yaml
   flatpak run --command=flatpak-builder-lint org.flatpak.Builder manifest com.keepraw.music.yaml
   flatpak run --command=flatpak-builder-lint org.flatpak.Builder repo repo
   flatpak run com.keepraw.music
   ```

   `flathub-build` leaves `builddir/`, `repo/` and `.flatpak-builder/` behind (about 6 GB): delete them before committing, they must not be in the PR. `flatpak run` uses the app's real data folder, `~/.var/app/com.keepraw.music`, and migrates whatever an earlier build left there: move it aside first if it holds anything to keep.

4. Commit only the five entries of the table above, push, and open the PR against **`new-pr`**, titled **`Add com.keepraw.music`**. Fill in the PR template yourself: Flathub closes PRs that drop the template or read as generated text. Explain each permission (the manifest's comments say what needs each one):

   - `--share=network`: online lookups (lyrics, artist data, MusicBrainz, scrobbling), podcasts and web radio, the plugin store, Keepraw Music Server, WebDAV and SMB shares, the opt-in DLNA and MPD servers. An in-app offline mode turns it all off.
   - `--filesystem=xdg-music`: the default library, written to by the tag editor, lyrics sidecars and dropped files copied into `~/Music/Keepraw Music`. Other folders come through the FileChooser portal.
   - `--own-name=org.mpris.MediaPlayer2.keepraw`: MPRIS media controls, under the name the app registers.
   - `--own-name=com.keepraw.music.SingleInstance`: the single-instance lock of Tauri's plugin, named after the Tauri identifier `com.keepraw.music`. Without it, opening a file while Keepraw Music runs starts a second copy on the same databases.
   - `--talk-name=org.kde.StatusNotifierWatcher`: the tray icon.
   - `--talk-name=org.freedesktop.Notifications`: track-change notifications (off by default).
   - `--filesystem=xdg-run/app/com.discordapp.Discord:create` and `xdg-run/discord-ipc-0..3`: Discord Rich Presence's socket, from the Discord Flatpak or a host install (on by default, a switch in Settings).
   - `--socket=pulseaudio`, `--device=dri`, `--socket=wayland`, `--socket=fallback-x11`, `--share=ipc`: sound and display.

5. Answer the review in the same PR (never close it, never merge `master` into it). Once the comments are settled, comment `bot, build` for a test build.

## After the merge

Flathub creates `flathub/com.keepraw.music` and invites the submitter as a collaborator: accept the invite, it expires.

**Verify the domain**, so the app shows as verified:

1. Log in at <https://flathub.org/login>, open the Developer Portal, the app, then **Verification**, and choose the website method. It shows the app's token, which never changes.
2. Publish it at **`https://github.com/zzvw/Keepraw-Music.well-known/org.flathub.VerifiedApps.txt`**, in the `keepraw-music-landing` repository (Cloudflare Pages). Plain text, one token per line, `#` lines ignored:

   ```text
   # com.keepraw.music
   <token from the Verification page>
   ```

   HTTPS is required; a redirect is followed. Check that the URL answers the file as it is (not the site's 404 page), then press **Verify** on the portal.

(The portal also offers a DNS TXT record at `_flathub.keepraw.app`.)

## Every release after that

Each version is one PR to `flathub/com.keepraw.music` (branch from `master`, PR against `master`):

1. The release entry in the metainfo and fresh generated sources, before the tag, as above.
2. In the Flathub repository, in this order: copy the manifest and `flathub.json` again from `packaging/flatpak/flathub/` at the new tag if they changed since the last release (`flathub.json` holds the architectures Flathub builds; a file removed there is removed in the Flathub repository too), and `cargo-sources.json` and `node-sources.json` from that tag (`git show vX.Y.Z:packaging/flatpak/generated/...`); then set `tag` and `commit` to the new tag, as in [Filling in `commit`](#filling-in-commit), since a manifest copied afterwards would bring back the old values.
3. Flathub's bot builds the PR; merging it publishes the update to every user within hours.

A pre-release never goes there: Flathub's stable repository takes stable releases only.
