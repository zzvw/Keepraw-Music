# AUR `keepraw-music-bin`

A `-bin` package that downloads the official `.deb` from GitHub
Releases and unpacks it into the Arch filesystem layout. Updates land
on AUR automatically through `.github/workflows/aur.yml` after every
new GitHub release.

## First-time setup (one-off, by hand)

1. Create an [AUR account](https://aur.archlinux.org/register/) for
   the maintainer.
2. Generate an SSH key dedicated to AUR pushes and add the public
   half to your AUR profile (Account → SSH Public Key):
   ```sh
   ssh-keygen -t ed25519 -f ~/.ssh/aur -C 'aur:keepraw-music'
   cat ~/.ssh/aur.pub
   ```
3. Reserve the package name:
   ```sh
   git clone ssh://aur@aur.archlinux.org/keepraw-music-bin.git ~/aur/keepraw-music-bin
   ```
   (the AUR creates the empty repo on first connect when no package
   with that name exists)
4. Drop the PKGBUILD in, generate `.SRCINFO`, and push:
   ```sh
   cp packaging/aur/PKGBUILD ~/aur/keepraw-music-bin/
   cd ~/aur/keepraw-music-bin
   updpkgsums
   makepkg --printsrcinfo > .SRCINFO
   git add PKGBUILD .SRCINFO
   git commit -m 'Initial release: 0.1.0-1'
   git push -u origin master
   ```
5. In the Keepraw Music GitHub repo, add the AUR private key as the
   `AUR_SSH_PRIVATE_KEY` secret (Settings → Secrets → Actions). The
   release workflow uses it to push subsequent updates.

## Keywords

The keywords shown on the package page are not read from the PKGBUILD:
`makepkg --printsrcinfo` has no such field, so `.SRCINFO` never carries
them. They are set on the AUR itself, by the maintainer, over the same
SSH key that pushes the package, and they stay until set again:

```bash
ssh -i ~/.ssh/aur aur@aur.archlinux.org set-keywords keepraw-music-bin \
  music-player audio-player local-first offline-music \
  music-library hi-res-audio bit-perfect flac \
  dsd gapless-playback crossfade lyrics \
  smart-playlists musicbrainz dlna plugins \
  tauri
```

The list follows the repository's topics.

## Per-release process

Once the secret is in place, no manual AUR work is needed: the
`aur` workflow takes over after every successful GitHub release.

To smoke-test the build locally:

```sh
cd packaging/aur
cp PKGBUILD /tmp/keepraw-music-aur && cd /tmp/keepraw-music-aur
updpkgsums
makepkg -si
```
