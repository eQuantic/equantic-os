# Prior art: what upstream provides, and how Fedora, Debian, Ubuntu and the closest peers built it

Before a mechanism is designed, ask in order, and read each answer in documentation **and in source**:

1. **What does the upstream project already provide?** eQuanticOS builds systemd, Mesa, Smithay and
   the rest from their own sources, and most of what a distribution needs (a boot loader, an update
   tool, a partitioner, a session manager) is already there, specified by the
   [UAPI group](https://uapi-group.org/specifications/) and written by the people who maintain it.
   `openspec/config.yaml` says to prefer it; a design that builds its own piece says why.
2. **How does Fedora solve it?** Fedora is the reference distribution. It ships upstream as upstream
   makes it, many of the people who write systemd, Mesa, GNOME and libinput work in it, it is usually
   first to adopt what they build, and its image-based editions (Silverblue, CoreOS, bootc) answer the
   questions of a sealed system at scale.
3. **How did Fedora, Debian, Ubuntu and the area's peers build it?** Debian builds for more
   architectures than the others and is where reproducible builds and cross-bootstrapping were worked
   out; Ubuntu takes Debian to the desktop and the cloud, and Ubuntu Core is its sealed system. The
   three update packages in place and draw with someone else's compositor, so each area also names
   the projects closest to eQuanticOS there:

| Area | The closest peers |
|---|---|
| The build and the toolchain | Buildroot, Yocto, Arch (PKGBUILD), NixOS, Alpine: forge's peers |
| Boot, disk layout and updates, trust, first boot | GNOME OS (the closest twin), Fedora Silverblue, CoreOS and bootc, ChromeOS, SteamOS, Ubuntu Core |
| Graphics, the compositor and the shell, input, text, sessions | GNOME Shell and Mutter, KDE KWin, COSMIC's cosmic-comp (on Smithay, as ours is), niri, wlroots and Sway; macOS is the quality bar |
| Accessibility | GNOME (Mutter, the shell, Settings), KDE KWin, COSMIC's cosmic-comp and niri (both on Smithay); macOS and Windows set the bar |
| Images and the photo library | GNOME's Loupe and the old Photos, KDE's Gwenview, Koko and digiKam, Shotwell, Fotema, Immich; Apple's Photos sets the bar |
| App icons | GNOME's and KDE's guidelines, elementary, and Flathub's rules for the icons apps ship; Apple, Google and Microsoft set the bar |
| Networking | the three distributions' own choices, and what the peers above ship |

How the system looks and behaves asks Apple first: its Human Interface Guidelines are where a design
of the shell, the apps or the icons starts (`CLAUDE.md`, Rules of the design), and the questions
above then apply to the mechanisms under it.

Their answers have been tested by more machines and more people than eQuanticOS will see for years.
Reading their source is how we find the questions they already answered, the cases they found the
hard way, and the shape that survived.

The rules:

- **The idea, never the code.** eQuanticOS is MIT. Most of what these projects ship is GPL or LGPL,
  and a distribution's packaging carries a licence of its own. Learning which configure flags a
  `.spec` passes, or which units a target pulls in, is learning a fact we may use; copying a patch, a
  script, a unit file or a test brings another licence into this tree. What we take is written again
  in eQuanticOS's terms. The rule holds even where a licence would allow the copy, as with Fedora's
  spec files (MIT unless they say otherwise), Arch's packaging (0BSD) or Smithay's anvil (MIT): the
  point is to understand the mechanism and write it for this system, and a copy skips exactly that.
- **A design opens with its prior art.** Its Prior art section says what upstream provides and
  whether we use it, how Fedora solves it, what Debian, Ubuntu and the area's peers do, why they got
  there (the change proposal, the bug, the design document, when there is one), what it costs the
  people who use it, and what eQuanticOS does better or differently. "Fedora does X, so we do X" is
  not an argument, and a deliberate difference is defended on its merits. When a distribution has no
  answer (Debian has no image-based update), the design says so: an absence is part of the answer.
- **Read the source when the documentation stops.** A link below names a file. For one file: `gh api`
  on GitHub; a GitLab instance's API (`/api/v4/projects/<group%2Frepo>/repository/files/<path>/raw?ref=<branch>`)
  on gitlab.gnome.org, gitlab.freedesktop.org, invent.kde.org, salsa.debian.org, gitlab.archlinux.org
  and gitlab.alpinelinux.org; `src.fedoraproject.org/rpms/<name>/raw/rawhide/f/<file>` for a Fedora
  package. To walk a subsystem, a shallow sparse clone (`git clone --depth 1 --filter=blob:none --sparse`,
  then `git sparse-checkout set <folder>`) in a temporary directory outside this tree: the host disk
  is case-insensitive, and the kernel's tree has names that differ only by case.

The links name each project's default branch, so a file can move. They were checked on 2026-12-15,
the Accessibility, Images and App icons areas' on 2026-12-19. When one breaks, fix it here in the
same change that found it.

## The projects

| | Source | Documentation | How it decides | Licence |
|---|---|---|---|---|
| Fedora | [src.fedoraproject.org](https://src.fedoraproject.org/) (`rpms/<name>`, branch `rawhide`) | [docs.fedoraproject.org](https://docs.fedoraproject.org/), [packaging guidelines](https://docs.fedoraproject.org/en-US/packaging-guidelines/) | [the Changes policy](https://docs.fedoraproject.org/en-US/operations/changes_policy/): a wiki page for every change | spec files MIT unless they say otherwise ([legal](https://docs.fedoraproject.org/en-US/legal/misc/)); the software keeps its own |
| Debian | salsa.debian.org, one project per package (its `Vcs-Browser`); [sources.debian.org](https://sources.debian.org/) | [debian.org/doc](https://www.debian.org/doc/), [the Policy Manual](https://www.debian.org/doc/debian-policy/), [the Developer's Reference](https://www.debian.org/doc/manuals/developers-reference/) | [DEPs](https://dep-team.pages.debian.net/), [the Technical Committee](https://www.debian.org/devel/tech-ctte), [the Constitution](https://www.debian.org/devel/constitution) | each package's `debian/copyright` |
| Ubuntu | [Launchpad](https://launchpad.net/ubuntu) (`git.launchpad.net/ubuntu/+source/<name>`, which refuses automated clients) | [documentation.ubuntu.com](https://documentation.ubuntu.com/), [how Ubuntu is made](https://ubuntu.com/project/docs/how-ubuntu-is-made/) | [the Technical Board](https://ubuntu.com/community/docs/governance/technical-board), [project discussion](https://discourse.ubuntu.com/c/project/307) | per package |
| systemd | [systemd/systemd](https://github.com/systemd/systemd) | [systemd.io](https://systemd.io/), [man pages](https://www.freedesktop.org/software/systemd/man/latest/), [UAPI specifications](https://uapi-group.org/specifications/) | issues and pull requests ([contributing](https://systemd.io/CONTRIBUTING/)) | LGPL-2.1-or-later, some parts GPL-2.0-or-later |
| Mesa | [mesa/mesa](https://gitlab.freedesktop.org/mesa/mesa) | [docs.mesa3d.org](https://docs.mesa3d.org/) | [submitting patches](https://docs.mesa3d.org/submittingpatches.html) | MIT for the core, per file for the rest ([licence](https://docs.mesa3d.org/license.html)) |
| Smithay | [Smithay/smithay](https://github.com/Smithay/smithay) | [the handbook](https://smithay.github.io/book/), [the API](https://docs.rs/smithay/0.7.0/smithay/) | [CONTRIBUTING.md](https://github.com/Smithay/smithay/blob/master/CONTRIBUTING.md) | MIT |
| GNOME OS | [gnome-build-meta](https://gitlab.gnome.org/GNOME/gnome-build-meta) | [os.gnome.org](https://os.gnome.org/) | GNOME's release team ([README](https://gitlab.gnome.org/GNOME/gnome-build-meta/-/blob/master/README.md)) | MIT |
| Fedora Silverblue, CoreOS, bootc | [rpm-ostree](https://github.com/coreos/rpm-ostree), [fedora-coreos-config](https://github.com/coreos/fedora-coreos-config), [bootc](https://github.com/bootc-dev/bootc) | [Atomic Desktops](https://docs.fedoraproject.org/en-US/atomic-desktops/), [Fedora CoreOS](https://docs.fedoraproject.org/en-US/fedora-coreos/), [bootc.dev](https://bootc.dev/bootc/) | Fedora's changes, [fedora-coreos-tracker](https://github.com/coreos/fedora-coreos-tracker), bootc's [GOVERNANCE.md](https://github.com/bootc-dev/bootc/blob/main/GOVERNANCE.md) | rpm-ostree GPL and LGPL; bootc Apache-2.0 or MIT |
| ChromeOS | [platform2](https://chromium.googlesource.com/chromiumos/platform2), [docs](https://chromium.googlesource.com/chromiumos/docs) | [ChromiumOS docs](https://chromium.googlesource.com/chromiumos/docs/+/HEAD/README.md), [design docs](https://www.chromium.org/chromium-os/chromiumos-design-docs/) | review in Gerrit ([contributing](https://chromium.googlesource.com/chromiumos/docs/+/HEAD/contributing.md)) | BSD-3-Clause |
| SteamOS | mostly unpublished; its session compositor, [gamescope](https://github.com/ValveSoftware/gamescope) | [SteamOS](https://store.steampowered.com/steamos/) | no public process | gamescope BSD-2-Clause |
| Ubuntu Core | [snapd](https://github.com/canonical/snapd) | [documentation.ubuntu.com/core](https://documentation.ubuntu.com/core/) | Ubuntu's | snapd GPL-3.0 |
| Buildroot | [buildroot](https://gitlab.com/buildroot.org/buildroot) | [the manual](https://buildroot.org/downloads/manual/manual.html) | its mailing list | GPL-2.0-or-later |
| Yocto Project | [openembedded-core](https://github.com/openembedded/openembedded-core), [bitbake](https://github.com/openembedded/bitbake) (mirrors) | [docs.yoctoproject.org](https://docs.yoctoproject.org/) | its mailing lists | MIT, some parts GPL-2.0-only |
| Arch Linux | [packaging](https://gitlab.archlinux.org/archlinux/packaging/packages) (one repository per package), [pacman](https://gitlab.archlinux.org/pacman/pacman) | [ArchWiki](https://wiki.archlinux.org/title/Arch_Linux), [package guidelines](https://wiki.archlinux.org/title/Arch_package_guidelines) | [RFCs](https://rfc.archlinux.page/) | packaging 0BSD |
| NixOS | [nixpkgs](https://github.com/NixOS/nixpkgs) | [the NixOS manual](https://nixos.org/manual/nixos/stable/), [the Nixpkgs manual](https://nixos.org/manual/nixpkgs/stable/) | [RFCs](https://github.com/NixOS/rfcs/blob/master/README.md) | nixpkgs MIT |
| Alpine Linux | [aports](https://gitlab.alpinelinux.org/alpine/aports), [abuild](https://gitlab.alpinelinux.org/alpine/abuild) | [`APKBUILD.5.scd`](https://gitlab.alpinelinux.org/alpine/abuild/-/blob/master/APKBUILD.5.scd) | | each APKBUILD's `license=` |
| GNOME Shell and Mutter | [gnome-shell](https://gitlab.gnome.org/GNOME/gnome-shell), [mutter](https://gitlab.gnome.org/GNOME/mutter) | [developer.gnome.org](https://developer.gnome.org/documentation/), [the HIG](https://developer.gnome.org/hig/) | [the GNOME handbook](https://handbook.gnome.org/) | GPL-2.0-or-later |
| KDE KWin | [plasma/kwin](https://invent.kde.org/plasma/kwin) | [develop.kde.org](https://develop.kde.org/docs/), [the KWin wiki](https://community.kde.org/KWin), [the HIG](https://develop.kde.org/hig/) | [KDE Goals](https://community.kde.org/Goals), [policies](https://community.kde.org/Policies) | GPL-2.0-or-later |
| COSMIC | [cosmic-comp](https://github.com/pop-os/cosmic-comp), [cosmic-epoch](https://github.com/pop-os/cosmic-epoch) | [libcosmic](https://pop-os.github.io/libcosmic/cosmic/) | issues on cosmic-epoch | GPL-3.0-only |
| niri | [niri-wm/niri](https://github.com/niri-wm/niri) | [niri's site](https://niri-wm.github.io/niri/) | [CONTRIBUTING.md](https://github.com/niri-wm/niri/blob/main/CONTRIBUTING.md) | GPL-3.0-or-later |
| wlroots and Sway | [wlroots](https://gitlab.freedesktop.org/wlroots/wlroots), [sway](https://github.com/swaywm/sway) | [wayland.freedesktop.org](https://wayland.freedesktop.org/) | [CONTRIBUTING.md](https://gitlab.freedesktop.org/wlroots/wlroots/-/blob/master/CONTRIBUTING.md); protocols by [GOVERNANCE.md](https://gitlab.freedesktop.org/wayland/wayland-protocols/-/blob/main/GOVERNANCE.md) | MIT |
| macOS | closed | [the Human Interface Guidelines](https://developer.apple.com/design/human-interface-guidelines/) | Apple's | proprietary: read and measured, never reproduced |

## By area

Each area opens with its question and with the wiki page that says what eQuanticOS does today.

### The build and the toolchain

How a compiler is had from nothing, how a build aims at another architecture through a sysroot, how a
source is pinned and checked, how a build is keyed so it can be reused, and how its output comes out
the same byte for byte. Here: [Forge](https://github.com/eQuantic/equantic-os/wiki/Forge),
[Toolbox](https://github.com/eQuantic/equantic-os/wiki/Toolbox),
[Recipes](https://github.com/eQuantic/equantic-os/wiki/Recipes).

- Upstream: the [`SOURCE_DATE_EPOCH` specification](https://reproducible-builds.org/specs/source-date-epoch/),
  the one variable every tool clamps its timestamps to, and
  [reproducible-builds.org's documentation](https://reproducible-builds.org/docs/);
  [Bootstrappable builds](https://bootstrappable.org/) and live-bootstrap's
  [`steps/manifest`](https://github.com/fosslinux/live-bootstrap/blob/master/steps/manifest) (from a
  hex0 seed through `tcc` and four versions of `gcc`, each step built by the one before it) with
  [`steps/SHA256SUMS.pkgs`](https://github.com/fosslinux/live-bootstrap/blob/master/steps/SHA256SUMS.pkgs)
  (a checksum for every intermediate package).
- Fedora: the distribution-wide flags in redhat-rpm-config's
  [`macros`](https://src.fedoraproject.org/rpms/redhat-rpm-config/blob/rawhide/f/macros)
  (`%build_cflags`, `%build_ldflags`, `%_hardened_build`, `%clamp_mtime_to_source_date_epoch`),
  explained in [`buildflags.md`](https://src.fedoraproject.org/rpms/redhat-rpm-config/blob/rawhide/f/buildflags.md);
  a fresh chroot for every build in mock's
  [`buildroot.py`](https://github.com/rpm-software-management/mock/blob/main/mock/py/mockbuild/buildroot.py);
  reproducibility after the fact, in the changes
  [Clamp mtimes to `SOURCE_DATE_EPOCH`](https://fedoraproject.org/wiki/Changes/ReproducibleBuildsClampMtimes) and
  [Reproducible package builds](https://fedoraproject.org/wiki/Changes/ReproduciblePackageBuilds),
  whose tool is [add-determinism](https://github.com/keszybz/add-determinism/tree/main/src).
- Debian: the default flags and hardening in dpkg's
  [`Vendor/Debian.pm`](https://salsa.debian.org/dpkg-team/dpkg/-/blob/main/scripts/Dpkg/Vendor/Debian.pm)
  (`add_build_flags`), handed out by [dpkg-buildflags(1)](https://manpages.debian.org/unstable/dpkg-dev/dpkg-buildflags.1.en.html);
  a throwaway chroot for every build in sbuild's
  [`Sbuild/Build.pm`](https://salsa.debian.org/debian/sbuild/-/blob/main/lib/Sbuild/Build.pm)
  (`run_chroot_session`); the order and the patches that cross-bootstrap a new architecture in
  rebootstrap's [`bootstrap.sh`](https://salsa.debian.org/helmutg/rebootstrap/-/blob/master/bootstrap.sh)
  (`cross_build_setup`, `cross_build`); docs:
  [CrossBuildPackagingGuidelines](https://wiki.debian.org/CrossBuildPackagingGuidelines),
  [ReproducibleBuilds](https://wiki.debian.org/ReproducibleBuilds), and the tool that removes what
  varies, [`strip-nondeterminism`](https://salsa.debian.org/reproducible-builds/strip-nondeterminism/-/blob/master/bin/strip-nondeterminism).
- Ubuntu: builds the Debian way, with sbuild in a chroot on a throwaway builder:
  [Launchpad's build farm](https://ubuntu.com/docs/launchpad/developer/reference/services/build-farm/).
- Buildroot: [`pkg-generic.mk`](https://gitlab.com/buildroot.org/buildroot/-/blob/master/package/pkg-generic.mk)
  (`inner-generic-package`, `$(2)_HASH_FILES`, the `BR2_REPRODUCIBLE` branch) and
  [`check-hash`](https://gitlab.com/buildroot.org/buildroot/-/blob/master/support/download/check-hash)
  (`check_one_hash`); a meson cross file written for each package by
  [`pkg-meson.mk`](https://gitlab.com/buildroot.org/buildroot/-/blob/master/package/pkg-meson.mk) from
  [`cross-compilation.conf.in`](https://gitlab.com/buildroot.org/buildroot/-/blob/master/support/misc/cross-compilation.conf.in);
  the compiler wrapper that adds `--sysroot`, in
  [`toolchain/`](https://gitlab.com/buildroot.org/buildroot/-/tree/master/toolchain)
  (`toolchain-wrapper.c`); docs: [the manual](https://buildroot.org/downloads/manual/manual.html).
- Yocto: a task keyed by its own inputs and its dependencies' hashes in BitBake's
  [`siggen.py`](https://github.com/openembedded/bitbake/blob/master/lib/bb/siggen.py)
  (`get_taskhash`, `SignatureGeneratorUniHashMixIn`), and reused from the shared state cache by
  [`sstate.bbclass`](https://github.com/openembedded/openembedded-core/blob/master/meta/classes-global/sstate.bbclass)
  (`sstate_checkhashes`, `sstate_installpkg`) instead of rebuilt; a sysroot per recipe in
  [`staging.bbclass`](https://github.com/openembedded/openembedded-core/blob/master/meta/classes-global/staging.bbclass);
  docs: [the shared state cache](https://docs.yoctoproject.org/overview-manual/concepts.html#shared-state-cache),
  [hash equivalence](https://docs.yoctoproject.org/overview-manual/concepts.html#hash-equivalence),
  [reproducible builds](https://docs.yoctoproject.org/test-manual/reproducible-builds.html). The
  source links are the official mirrors under `github.com/openembedded`.
- Arch: [`makepkg.sh.in`](https://gitlab.archlinux.org/pacman/pacman/-/blob/master/scripts/makepkg.sh.in)
  (`download_sources`, `run_build`, `run_package`),
  [`verify_checksum.sh.in`](https://gitlab.archlinux.org/pacman/pacman/-/blob/master/scripts/libmakepkg/integrity/verify_checksum.sh.in)
  (`check_checksums`); devtools'
  [`makerepropkg.in`](https://gitlab.archlinux.org/archlinux/devtools/-/blob/master/src/makerepropkg.in),
  which rebuilds a published package from its recorded buildinfo in a clean chroot to prove it
  reproduces; docs: [PKGBUILD(5)](https://man.archlinux.org/man/PKGBUILD.5),
  [reproducible builds](https://wiki.archlinux.org/title/Reproducible_builds) and
  [their status](https://reproducible.archlinux.org/).
- NixOS: the standard environment rebuilt stage by stage from a small binary seed in
  [`pkgs/stdenv/linux/default.nix`](https://github.com/NixOS/nixpkgs/blob/master/pkgs/stdenv/linux/default.nix)
  (`stageFun`); the build phases in
  [`setup.sh`](https://github.com/NixOS/nixpkgs/blob/master/pkgs/stdenv/generic/setup.sh)
  (`genericBuild`); dependencies split by the platform they run on in
  [`make-derivation.nix`](https://github.com/NixOS/nixpkgs/blob/master/pkgs/stdenv/generic/make-derivation.nix)
  (`depsBuildBuild`, `nativeBuildInputs`, `strictDeps`); every download keyed by its hash in
  [`fetchurl/default.nix`](https://github.com/NixOS/nixpkgs/blob/master/pkgs/build-support/fetchurl/default.nix);
  docs: [cross-compilation](https://nixos.org/manual/nixpkgs/stable/#chap-cross).
- Alpine: [`abuild.in`](https://gitlab.alpinelinux.org/alpine/abuild/-/blob/master/abuild.in)
  (`default_fetch`, `default_validate`, `sha512sums`); a cross bootstrap in passes in aports'
  [`scripts/bootstrap.sh`](https://gitlab.alpinelinux.org/alpine/aports/-/blob/master/scripts/bootstrap.sh),
  where `BOOTSTRAP=nolibc` and `nocc` make the same APKBUILD build less; docs:
  [`APKBUILD.5.scd`](https://gitlab.alpinelinux.org/alpine/abuild/-/blob/master/APKBUILD.5.scd).

### Boot

How the boot loader finds and picks an entry, how a kernel, an initrd and a command line become one
signed EFI binary, and what the initrd does before it hands over to the real root. Here:
[Boot process](https://github.com/eQuantic/equantic-os/wiki/BootProcess).

- Upstream: [`src/boot/boot.c`](https://github.com/systemd/systemd/blob/main/src/boot/boot.c)
  (`config_load_all_entries`, `config_select_default_entry`, `boot_entry_bump_counters`),
  the stub inside a UKI in [`src/boot/stub.c`](https://github.com/systemd/systemd/blob/main/src/boot/stub.c)
  (`measure_sections`, `linux_exec`), and
  [`src/ukify/ukify.py`](https://github.com/systemd/systemd/blob/main/src/ukify/ukify.py)
  (`make_uki`, `join_initrds`, `merge_sbat`); docs:
  [systemd-boot(7)](https://www.freedesktop.org/software/systemd/man/latest/systemd-boot.html),
  [systemd-stub(7)](https://www.freedesktop.org/software/systemd/man/latest/systemd-stub.html),
  [ukify(1)](https://www.freedesktop.org/software/systemd/man/latest/ukify.html),
  [kernel-install(8)](https://www.freedesktop.org/software/systemd/man/latest/kernel-install.html),
  [bootup(7)](https://www.freedesktop.org/software/systemd/man/latest/bootup.html),
  [the initrd interface](https://systemd.io/INITRD_INTERFACE/),
  [the boot loader interface](https://systemd.io/BOOT_LOADER_INTERFACE/), and the UAPI group's
  [Boot Loader Specification](https://uapi-group.org/specifications/specs/boot_loader_specification/)
  and [Unified Kernel Images](https://uapi-group.org/specifications/specs/unified_kernel_image/).
- Fedora: dracut, from [dracut-ng](https://github.com/dracut-ng/dracut-ng/blob/main/dracut.sh)
  (`--uefi`, `--ukify`: it calls `ukify build` when it is there, and falls back to `objcopy` on the
  stub), a module per concern, each saying what it needs and what it copies in, as
  [`11systemd-initrd`](https://github.com/dracut-ng/dracut-ng/blob/main/modules.d/11systemd-initrd/module-setup.sh)
  and [`74squash-erofs`](https://github.com/dracut-ng/dracut-ng/blob/main/modules.d/74squash-erofs/module-setup.sh);
  the changes [Boot Loader Spec by default](https://fedoraproject.org/wiki/Changes/BootLoaderSpecByDefault),
  [Unified kernel support, phase 1](https://fedoraproject.org/wiki/Changes/Unified_Kernel_Support_Phase_1)
  and [phase 2](https://fedoraproject.org/wiki/Changes/Unified_Kernel_Support_Phase_2).
- Debian: initramfs-tools, a shell `init` and not systemd:
  [`init`](https://salsa.debian.org/kernel-team/initramfs-tools/-/blob/debian/latest/init) (script
  stages `init-top`, `init-premount`, `init-bottom`, with `maybe_break` between them) and
  [`mkinitramfs`](https://salsa.debian.org/kernel-team/initramfs-tools/-/blob/debian/latest/mkinitramfs)
  (`auto_add_modules`, `copy_exec`); docs:
  [initramfs-tools(7)](https://manpages.debian.org/unstable/initramfs-tools-core/initramfs-tools.7.en.html),
  [UEFI](https://wiki.debian.org/UEFI).
- Ubuntu Core: a systemd initrd and a UKI built in
  [`bin/ubuntu-core-initramfs`](https://github.com/canonical/core-initrd/blob/main/bin/ubuntu-core-initramfs)
  (`create_initrd`, `create_efi`), explained in its
  [`ARCHITECTURE.md`](https://github.com/canonical/core-initrd/blob/main/ARCHITECTURE.md); snapd's
  [`boot/`](https://github.com/snapcore/snapd/tree/master/boot), where
  [`assets.go`](https://github.com/snapcore/snapd/blob/master/boot/assets.go) (`trustedAssetsCache`)
  keeps the hash of each trusted boot asset; docs:
  [recovery modes](https://documentation.ubuntu.com/core/explanation/recovery-modes/).
- GNOME OS: one UKI per image in
  [`elements/gnomeos/signed-boot.bst`](https://gitlab.gnome.org/GNOME/gnome-build-meta/-/blob/master/elements/gnomeos/signed-boot.bst)
  (`ukify build`, add-on UKIs in `.efi.extra.d/` for options such as safe mode, `mount.usrfstype=erofs`
  on the command line), shim and systemd-boot into the ESP in
  [`signed-boot-common.bst`](https://gitlab.gnome.org/GNOME/gnome-build-meta/-/blob/master/elements/gnomeos/signed-boot-common.bst),
  and a reproducible cpio from a sorted file list in
  [`initramfs/image.bst`](https://gitlab.gnome.org/GNOME/gnome-build-meta/-/blob/master/elements/gnomeos/initramfs/image.bst);
  docs: [GNOME OS](https://os.gnome.org/).
- Arch: [`mkinitcpio`](https://gitlab.archlinux.org/archlinux/mkinitcpio/mkinitcpio/-/blob/master/mkinitcpio)
  (`build_image`, `uki_init`) and its hooks in
  [`install/`](https://gitlab.archlinux.org/archlinux/mkinitcpio/mkinitcpio/-/tree/master/install);
  docs: [Unified kernel image](https://wiki.archlinux.org/title/Unified_kernel_image),
  [systemd-boot](https://wiki.archlinux.org/title/Systemd-boot).
- ChromeOS: no boot entries at all; the firmware reads priority, tries and a successful bit from each
  kernel partition's GPT entry, in vboot's
  [`cgptlib.c`](https://chromium.googlesource.com/chromiumos/platform/vboot_reference/+/refs/heads/main/firmware/lib/cgptlib/cgptlib.c)
  (`GptNextKernelEntry`, `GptUpdateKernelEntry`) and
  [`2load_kernel.c`](https://chromium.googlesource.com/chromiumos/platform/vboot_reference/+/refs/heads/main/firmware/2lib/2load_kernel.c)
  (`vb2api_load_kernel`); docs: [Verified Boot](https://www.chromium.org/chromium-os/chromiumos-design-docs/verified-boot/),
  [user-land boot design](https://www.chromium.org/chromium-os/chromiumos-design-docs/boot-design/).

### Disk layout and updates

How a new version of the whole system is fetched, checked and written to the slot that is not
running, how the boot picks it up and falls back when it fails, how partitions are found and grown,
and how `/usr` is sealed. Here: [Disk layout](https://github.com/eQuantic/equantic-os/wiki/DiskLayout),
[Updates](https://github.com/eQuantic/equantic-os/wiki/Updates).

- Upstream: systemd-sysupdate, in
  [`sysupdate.c`](https://github.com/systemd/systemd/blob/main/src/sysupdate/sysupdate.c)
  (`context_discover_update_sets`, `context_acquire`, `context_update`: list the versions, take the
  newest, write it over the oldest slot) and
  [`sysupdate-transfer.c`](https://github.com/systemd/systemd/blob/main/src/sysupdate/sysupdate-transfer.c)
  (`transfer_read_definition`, `transfer_vacuum`); boot counting in systemd-boot's
  [`boot.c`](https://github.com/systemd/systemd/blob/main/src/boot/boot.c)
  (`boot_entry_bump_counters`) and in
  [`bless-boot.c`](https://github.com/systemd/systemd/blob/main/src/bless-boot/bless-boot.c)
  (`make_good`, `make_bad`); partitions added and grown by
  [`repart.c`](https://github.com/systemd/systemd/blob/main/src/repart/repart.c)
  (`context_grow_partitions`, `partition_format_verity_hash`); a verity `/usr` set up from the
  command line by [`veritysetup-generator.c`](https://github.com/systemd/systemd/blob/main/src/veritysetup/veritysetup-generator.c)
  (`create_usr_device`). Docs:
  [systemd-sysupdate(8)](https://www.freedesktop.org/software/systemd/man/latest/systemd-sysupdate.html),
  [sysupdate.d(5)](https://www.freedesktop.org/software/systemd/man/latest/sysupdate.d.html),
  [automatic boot assessment](https://systemd.io/AUTOMATIC_BOOT_ASSESSMENT/),
  [systemd-repart(8)](https://www.freedesktop.org/software/systemd/man/latest/systemd-repart.html),
  [repart.d(5)](https://www.freedesktop.org/software/systemd/man/latest/repart.d.html),
  [veritytab(5)](https://www.freedesktop.org/software/systemd/man/latest/veritytab.html), the UAPI
  group's [Discoverable Partitions Specification](https://uapi-group.org/specifications/specs/discoverable_partitions_specification/),
  and how the pieces fit, in [Fitting Everything Together](https://0pointer.net/blog/fitting-everything-together.html).
  mkosi, systemd's own image builder:
  [`mkosi/__init__.py`](https://github.com/systemd/mkosi/blob/main/mkosi/__init__.py)
  (`build_uki`, `make_image`), its stock
  [repart definitions](https://github.com/systemd/mkosi/tree/main/mkosi/resources/repart/definitions)
  and [`root-verity.md`](https://github.com/systemd/mkosi/blob/main/docs/root-verity.md).
- Fedora: Workstation updates packages in place, on a reboot into an offline transaction
  ([systemd.offline-updates(7)](https://www.freedesktop.org/software/systemd/man/latest/systemd.offline-updates.html),
  dnf5's [`offline.cpp`](https://github.com/rpm-software-management/dnf5/blob/main/dnf5/commands/offline/offline.cpp),
  the [feature page](https://fedoraproject.org/wiki/Features/OfflineSystemUpdates)). Its image-based
  editions:
  - ostree, under Silverblue and CoreOS: a deployment is a hardlinked tree and a boot entry, and the
    boot directory is swapped atomically, in
    [`ostree-sysroot-deploy.c`](https://github.com/ostreedev/ostree/blob/main/src/libostree/ostree-sysroot-deploy.c)
    (`ostree_sysroot_stage_tree`, `ostree_sysroot_finalize_staged`, `swap_bootloader`); docs:
    [atomic upgrades](https://ostreedev.github.io/ostree/atomic-upgrades/),
    [deployments](https://ostreedev.github.io/ostree/deployment/),
    [composefs with OSTree](https://ostreedev.github.io/ostree/composefs/).
  - bootc, the system shipped as an OCI image:
    [`deploy.rs`](https://github.com/bootc-dev/bootc/blob/main/crates/lib/src/deploy.rs)
    (`pull`, `deploy`), and rollback by swapping two boot entries in
    [`rollback.rs`](https://github.com/bootc-dev/bootc/blob/main/crates/lib/src/bootc_composefs/rollback.rs)
    (`rename_exchange_bls_entries`); docs:
    [upgrades and rollback](https://bootc.dev/bootc/bootc-upgrades.7.html),
    [boot failure detection](https://bootc.dev/bootc/bootc-boot-failure-detection.7.html),
    [the composefs backend](https://bootc.dev/bootc/bootc-composefs.7.html).
  - composefs, an erofs image of the metadata over a content-addressed store, with fs-verity
    optionally required: [`lcfs-mount.c`](https://github.com/composefs/composefs/blob/main/libcomposefs/lcfs-mount.c)
    (`lcfs_mount_erofs`, `LCFS_MOUNT_FLAGS_REQUIRE_VERITY`).
  - greenboot, health checks that decide whether a boot was good:
    [README](https://github.com/fedora-iot/greenboot/blob/main/README.md) (`required.d`,
    `wanted.d`); CoreOS's update agent Zincati, which asks a graph server where to go in
    [`cincinnati/mod.rs`](https://github.com/coreos/zincati/blob/main/src/cincinnati/mod.rs) and
    decides when it may reboot in [`strategy/mod.rs`](https://github.com/coreos/zincati/blob/main/src/strategy/mod.rs);
    docs: [auto-updates and rollbacks](https://docs.fedoraproject.org/en-US/fedora-coreos/auto-updates/),
    [manual rollbacks](https://docs.fedoraproject.org/en-US/fedora-coreos/manual-rollbacks/).
- Debian: updates packages in place with apt, unattended if asked:
  [PeriodicUpdates](https://wiki.debian.org/PeriodicUpdates). Nothing image-based.
- Ubuntu: the same on the desktop:
  [automatic updates](https://ubuntu.com/server/docs/how-to/software/automatic-updates/). Ubuntu
  Core boots a new kernel or base in a "try" state and commits it only once it is marked good, in
  snapd's [`bootstate20.go`](https://github.com/canonical/snapd/blob/master/boot/bootstate20.go)
  (`markSuccessful`, `selectAndCommitSnapInitramfsMount`) and
  [`boot.go`](https://github.com/canonical/snapd/blob/master/boot/boot.go) (`MarkBootSuccessful`);
  docs: [storage layout](https://documentation.ubuntu.com/core/explanation/core-elements/storage-layout/),
  [recovery modes](https://documentation.ubuntu.com/core/explanation/recovery-modes/),
  [refresh control](https://documentation.ubuntu.com/core/explanation/refresh-control/).
- GNOME OS, the closest twin: sysupdate transfers for the verity and the `/usr` partitions,
  [`80-gnomeos-usr-verity.transfer`](https://gitlab.gnome.org/GNOME/gnome-build-meta/-/blob/master/files/sysupdate/80-gnomeos-usr-verity.transfer)
  and [`81-gnomeos-usr.transfer`](https://gitlab.gnome.org/GNOME/gnome-build-meta/-/blob/master/files/sysupdate/81-gnomeos-usr.transfer)
  (two GPT partitions of each kind are the A/B slots), and the UKI with its tries in its name,
  [`90-gnomeos-kernel.transfer`](https://gitlab.gnome.org/GNOME/gnome-build-meta/-/blob/master/files/sysupdate/90-gnomeos-kernel.transfer)
  (`TriesLeft=3`, `InstancesMax=2`); the layout in
  [`secure-repart-config/main`](https://gitlab.gnome.org/GNOME/gnome-build-meta/-/tree/master/files/secure-repart-config/main)
  (`20-usr-verity-A.conf`, `21-usr-A.conf`, `30-usr-verity-B.conf`, `31-usr-B.conf`, `50-root.conf`);
  the erofs `/usr` and its verity built offline by systemd-repart in
  [`usr/image.bst`](https://gitlab.gnome.org/GNOME/gnome-build-meta/-/blob/master/elements/gnomeos/usr/image.bst)
  (`--split=true`); docs: [GNOME OS](https://os.gnome.org/), [its documentation](https://os.gnome.org/docs).
- ChromeOS: update_engine writes the payload to the inactive slot in
  [`delta_performer.cc`](https://chromium.googlesource.com/aosp/platform/system/update_engine/+/refs/heads/master/payload_consumer/delta_performer.cc)
  (`DeltaPerformer`), hashes what it wrote in
  [`filesystem_verifier_action.cc`](https://chromium.googlesource.com/aosp/platform/system/update_engine/+/refs/heads/master/payload_consumer/filesystem_verifier_action.cc),
  and flips the GPT priority and tries in
  [`boot_control_chromeos.cc`](https://chromium.googlesource.com/aosp/platform/system/update_engine/+/refs/heads/master/cros/boot_control_chromeos.cc)
  (`SetActiveBootSlot`, `MarkBootSuccessful`); docs:
  [File System/Autoupdate](https://www.chromium.org/chromium-os/chromiumos-design-docs/filesystem-autoupdate/),
  [autoupdate details](https://www.chromium.org/chromium-os/chromiumos-design-docs/autoupdate-details/),
  [partition resizing](https://www.chromium.org/chromium-os/chromiumos-design-docs/partition-resizing/).
- SteamOS: A/B images written by RAUC and casync, as
  [Collabora describes it](https://www.collabora.com/news-and-blog/news-and-events/steamos-3-6-how-the-steam-deck-atomic-updates-are-improving.html);
  its own updater is not published. RAUC, a general A/B engine:
  [`install.c`](https://github.com/rauc/rauc/blob/master/src/install.c)
  (`determine_slot_states`, `handle_slot_install_plan`),
  [`mark.c`](https://github.com/rauc/rauc/blob/master/src/mark.c) (`r_mark_good`, `r_mark_bad`),
  one backend per boot loader in [`bootchooser.c`](https://github.com/rauc/rauc/blob/master/src/bootchooser.c);
  docs: [basics](https://rauc.readthedocs.io/en/latest/basic.html),
  [integration](https://rauc.readthedocs.io/en/latest/integration.html).

### Trust

Who holds which key, how the boot chain is signed and checked, how an update proves it comes from
the vendor, how TPM measurements bind a secret to the booted image, and how the CA bundle is made.
Here: [Updates](https://github.com/eQuantic/equantic-os/wiki/Updates#keys),
[Network and trust](https://github.com/eQuantic/equantic-os/wiki/NetworkAndTrust).

- Upstream: systemd-pull fetches `SHA256SUMS` and `SHA256SUMS.gpg` and checks the signature, in
  [`pull-common.c`](https://github.com/systemd/systemd/blob/main/src/import/pull-common.c)
  (`verify_gpg`, `pull_verify`); the boot chain in
  [`secure-boot.c`](https://github.com/systemd/systemd/blob/main/src/boot/secure-boot.c)
  (`secure_boot_enabled`, `install_security_override`) and
  [`sbsign.c`](https://github.com/systemd/systemd/blob/main/src/sbsign/sbsign.c); what sd-stub
  measures into which PCR in [`stub.c`](https://github.com/systemd/systemd/blob/main/src/boot/stub.c)
  (`TPM2_PCR_KERNEL_BOOT`), PCR 11 predicted and signed by
  [`measure-tool.c`](https://github.com/systemd/systemd/blob/main/src/measure/measure-tool.c)
  (`verb_calculate`, `verb_sign`), policies in
  [`pcrlock.c`](https://github.com/systemd/systemd/blob/main/src/pcrlock/pcrlock.c), and a disk key
  sealed to a policy in [`cryptenroll-tpm2.c`](https://github.com/systemd/systemd/blob/main/src/cryptenroll/cryptenroll-tpm2.c)
  (`enroll_tpm2`); docs: [TPM2 PCR measurements](https://systemd.io/TPM2_PCR_MEASUREMENTS/),
  [systemd-measure(1)](https://www.freedesktop.org/software/systemd/man/latest/systemd-measure.html),
  [systemd-pcrlock(8)](https://www.freedesktop.org/software/systemd/man/latest/systemd-pcrlock.html),
  [systemd-cryptenroll(1)](https://www.freedesktop.org/software/systemd/man/latest/systemd-cryptenroll.html).
  shim: [`shim.c`](https://github.com/rhboot/shim/blob/main/shim.c) (`verify_image`,
  `verify_sbat_section`), [`mok.c`](https://github.com/rhboot/shim/blob/main/mok.c)
  (`import_mok_state`), [`SBAT.md`](https://github.com/rhboot/shim/blob/main/SBAT.md), and what a
  distribution submits to have its shim signed by Microsoft,
  [shim-review](https://github.com/rhboot/shim-review/blob/main/README.md).
- Fedora: Secure Boot through shim and pesign,
  [`shim.spec`](https://src.fedoraproject.org/rpms/shim/blob/rawhide/f/shim.spec) and
  [`pesign.spec`](https://src.fedoraproject.org/rpms/pesign/blob/rawhide/f/pesign.spec), with
  [Secureboot](https://fedoraproject.org/wiki/Secureboot); keys held by a signing service,
  [sigul](https://pagure.io/sigul) and [robosignatory](https://pagure.io/robosignatory); the CA
  bundle made from Mozilla's `certdata.txt` and extracted through p11-kit, in
  [`ca-certificates.spec`](https://src.fedoraproject.org/rpms/ca-certificates/blob/rawhide/f/ca-certificates.spec)
  and [`update-ca-trust`](https://src.fedoraproject.org/rpms/ca-certificates/blob/rawhide/f/update-ca-trust);
  docs: [shared system certificates](https://docs.fedoraproject.org/en-US/quick-docs/using-shared-system-certificates/).
- Debian: a code-signing service that signs only what a package's template declares, in
  [`secure-boot-code-sign.py`](https://salsa.debian.org/ftp-team/code-signing/-/blob/master/secure-boot-code-sign.py)
  (`sign_efi`, `sign_kmod`); the archive keyring apt trusts, built by
  [debian-archive-keyring](https://salsa.debian.org/release-team/debian-archive-keyring/-/blob/master/Makefile);
  the CA bundle by [`update-ca-certificates`](https://salsa.debian.org/debian/ca-certificates/-/blob/master/sbin/update-ca-certificates);
  docs: [SecureBoot](https://wiki.debian.org/SecureBoot).
- Ubuntu: [Secure Boot](https://documentation.ubuntu.com/security/security-features/platform-protections/secure-boot/).
  Ubuntu Core seals the disk key to the TPM and seals it again before a boot asset changes, in
  snapd's [`seal.go`](https://github.com/canonical/snapd/blob/master/boot/seal.go)
  (`resealKeyToModeenvImpl`), over a predicted
  [`bootchain.go`](https://github.com/canonical/snapd/blob/master/boot/bootchain.go)
  (`BootChain`), and names a device's software in a signed
  [model assertion](https://github.com/canonical/snapd/blob/master/asserts/model.go); docs:
  [full disk encryption](https://documentation.ubuntu.com/core/explanation/full-disk-encryption/),
  [assertions](https://documentation.ubuntu.com/core/reference/assertions/).
- GNOME OS: no agreement with Microsoft, so the machine's owner enrols GNOME OS's keys:
  [`docs/keys.md`](https://gitlab.gnome.org/GNOME/gnome-build-meta/-/blob/master/docs/keys.md)
  (PK, KEK, DB, VENDOR, `IMPORT_MODE`), [`efi-keys.bst`](https://gitlab.gnome.org/GNOME/gnome-build-meta/-/blob/master/elements/gnomeos/efi-keys.bst)
  (`sbsiglist`), shim with its own vendor database in
  [`shim.bst`](https://gitlab.gnome.org/GNOME/gnome-build-meta/-/blob/master/elements/gnomeos-deps/shim.bst)
  (`VENDOR_DB_FILE`), the UKI signed and its PCR policy bound to the initrd in
  [`signed-boot.bst`](https://gitlab.gnome.org/GNOME/gnome-build-meta/-/blob/master/elements/gnomeos/signed-boot.bst)
  (`PolicyRef=initrd`), and `SHA256SUMS.gpg` signed at publication in
  [`publish-sysupdate-to-s3.sh`](https://gitlab.gnome.org/GNOME/gnome-build-meta/-/blob/master/.gitlab-ci/scripts/publish-sysupdate-to-s3.sh).
- ChromeOS: the root key in read-only firmware and the anti-rollback counter in the TPM, in
  [`2kernel.c`](https://chromium.googlesource.com/chromiumos/platform/vboot_reference/+/HEAD/firmware/2lib/2kernel.c)
  (`vb2_secdata_kernel_get`); an update payload signed and checked against a key the image ships, in
  [`payload_verifier.cc`](https://chromium.googlesource.com/aosp/platform/system/update_engine/+/refs/heads/master/payload_consumer/payload_verifier.cc)
  (`VerifySignature`); docs: [Verified Boot](https://www.chromium.org/chromium-os/chromiumos-design-docs/verified-boot/),
  [its crypto specification](https://www.chromium.org/chromium-os/chromiumos-design-docs/verified-boot-crypto/),
  [its data structures](https://www.chromium.org/chromium-os/chromiumos-design-docs/verified-boot-data-structures/).
- Arch: sbctl, with which the owner makes and enrols a PK, KEK and db of their own:
  [`enroll-keys.go`](https://github.com/Foxboron/sbctl/blob/master/cmd/sbctl/enroll-keys.go)
  (`RunEnrollKeys`), [`keys.go`](https://github.com/Foxboron/sbctl/blob/master/keys.go)
  (`SignFile`, `VerifyFile`); docs: [`sbctl.8.txt`](https://github.com/Foxboron/sbctl/blob/master/docs/sbctl.8.txt).
- NixOS: lanzaboote, a signed stub that carries the hashes of the kernel and the initrd and refuses
  any other, in [`thin.rs`](https://github.com/nix-community/lanzaboote/blob/master/rust/uefi/stub/src/thin.rs)
  (`check_hash`) and [`install.rs`](https://github.com/nix-community/lanzaboote/blob/master/rust/tool/systemd/src/install.rs)
  (`install_signed`); docs: [security requirements](https://github.com/nix-community/lanzaboote/blob/master/docs/explanation/security-requirements.md).
- ostree and bootc sign the content rather than the boot:
  [`ostree-sign.c`](https://github.com/ostreedev/ostree/blob/main/src/libostree/ostree-sign.c)
  (`ostree_sign_commit_verify`); docs: [bootc's threat model](https://bootc.dev/bootc/bootc-security.7.html).

### Graphics

How Mesa is configured and built, how it falls back to llvmpipe when there is no GPU driver, and how
a compositor drives KMS: atomic commits, page flips, and a frame started late enough to be fresh and
early enough to make the next vblank. Here: [Graphics](https://github.com/eQuantic/equantic-os/wiki/Graphics).

- Upstream: Mesa's [`meson.options`](https://gitlab.freedesktop.org/mesa/mesa/-/blob/main/meson.options)
  (`gallium-drivers`, `platforms`, `llvm`, `shared-llvm`, `gbm`) and
  [building with meson](https://docs.mesa3d.org/meson.html); the software path in
  [`sw_helper.h`](https://gitlab.freedesktop.org/mesa/mesa/-/blob/main/src/gallium/auxiliary/target-helpers/sw_helper.h)
  (`sw_screen_create_named`, which reads `GALLIUM_DRIVER`) and
  [`lp_screen.c`](https://gitlab.freedesktop.org/mesa/mesa/-/blob/main/src/gallium/drivers/llvmpipe/lp_screen.c)
  (`llvmpipe_create_screen`), from a DRM device to a driver name in
  [`loader.c`](https://gitlab.freedesktop.org/mesa/mesa/-/blob/main/src/loader/loader.c)
  (`loader_get_driver_for_fd`); docs: [LLVMpipe](https://docs.mesa3d.org/drivers/llvmpipe.html),
  [environment variables](https://docs.mesa3d.org/envvars.html). The kernel's
  [KMS documentation](https://docs.kernel.org/gpu/drm-kms.html). Smithay's
  [`DrmCompositor`](https://github.com/Smithay/smithay/blob/master/src/backend/drm/compositor/mod.rs)
  (`render_frame`, `queue_frame`, `frame_submitted`), its atomic surface in
  [`atomic.rs`](https://github.com/Smithay/smithay/blob/master/src/backend/drm/surface/atomic.rs)
  (`test_state`, `commit`, `page_flip`), and anvil's KMS loop in
  [`udev.rs`](https://github.com/Smithay/smithay/blob/master/anvil/src/udev.rs) (`run_udev`,
  `render_surface`); the pacing protocols
  [`presentation-time.xml`](https://gitlab.freedesktop.org/wayland/wayland-protocols/-/blob/main/stable/presentation-time/presentation-time.xml),
  [`commit-timing-v1.xml`](https://gitlab.freedesktop.org/wayland/wayland-protocols/-/blob/main/staging/commit-timing/commit-timing-v1.xml)
  and [`fifo-v1.xml`](https://gitlab.freedesktop.org/wayland/wayland-protocols/-/blob/main/staging/fifo/fifo-v1.xml).
- Fedora: [`mesa.spec`](https://src.fedoraproject.org/rpms/mesa/blob/rawhide/f/mesa.spec):
  llvmpipe is always in the list of drivers, the hardware drivers depend on the architecture.
- Debian: [`debian/rules`](https://salsa.debian.org/xorg-team/lib/mesa/-/blob/debian-unstable/debian/rules)
  (`GALLIUM_DRIVERS`, `-Dllvm=enabled`): llvmpipe wherever LLVM is available.
- Ubuntu: the same repository, on its
  [`ubuntu`](https://salsa.debian.org/xorg-team/lib/mesa/-/blob/ubuntu/debian/rules) branch
  (`confflags_GLES`: Ubuntu turns GLES 1 off).
- Mutter: frames paced by
  [`clutter-frame-clock.c`](https://gitlab.gnome.org/GNOME/mutter/-/blob/main/clutter/clutter/clutter-frame-clock.c)
  (`clutter_frame_clock_schedule_update`, `clutter_frame_clock_notify_presented`); KMS updates as
  objects built and committed on their own thread, in
  [`meta-kms-update.c`](https://gitlab.gnome.org/GNOME/mutter/-/blob/main/src/backends/native/meta-kms-update.c)
  and [`meta-kms-impl-device.c`](https://gitlab.gnome.org/GNOME/mutter/-/blob/main/src/backends/native/meta-kms-impl-device.c);
  [`meta-onscreen-native.c`](https://gitlab.gnome.org/GNOME/mutter/-/blob/main/src/backends/native/meta-onscreen-native.c)
  (`meta_onscreen_native_direct_scanout`).
- KWin: a primer in plain prose,
  [`src/backends/drm/overview.md`](https://invent.kde.org/plasma/kwin/-/blob/master/src/backends/drm/overview.md);
  commits on a dedicated thread in
  [`drm_commit_thread.cpp`](https://invent.kde.org/plasma/kwin/-/blob/master/src/backends/drm/drm_commit_thread.cpp)
  (`DrmCommitThread::estimateNextVblank`), and
  [`drm_pipeline.cpp`](https://invent.kde.org/plasma/kwin/-/blob/master/src/backends/drm/drm_pipeline.cpp)
  (`DrmPipeline::commitPipelinesAtomic`).
- cosmic-comp, on Smithay as ours is: a thread per output in
  [`src/backend/kms/surface/mod.rs`](https://github.com/pop-os/cosmic-comp/blob/master/src/backend/kms/surface/mod.rs)
  (`on_vblank`, `schedule_render`), and the render start counted back from the measured render time in
  [`timings.rs`](https://github.com/pop-os/cosmic-comp/blob/master/src/backend/kms/surface/timings.rs)
  (`next_render_time`, `avg_rendertime`).
- niri, also on Smithay: [`src/backend/tty.rs`](https://github.com/niri-wm/niri/blob/main/src/backend/tty.rs)
  (`on_vblank`, `pick_mode`) and a small clock that predicts the next vblank,
  [`src/frame_clock.rs`](https://github.com/niri-wm/niri/blob/main/src/frame_clock.rs)
  (`next_presentation_time`).
- wlroots: [`backend/drm/atomic.c`](https://gitlab.freedesktop.org/wlroots/wlroots/-/blob/master/backend/drm/atomic.c)
  (`atomic_device_commit`: a `DRM_MODE_ATOMIC_TEST_ONLY` commit first, then the real one).
- Arch, Alpine, Buildroot, Yocto, NixOS and GNOME OS configure the same build differently: Arch's
  [`PKGBUILD`](https://gitlab.archlinux.org/archlinux/packaging/packages/mesa/-/blob/main/PKGBUILD)
  builds every Gallium driver, Alpine's
  [`APKBUILD`](https://gitlab.alpinelinux.org/alpine/aports/-/blob/master/main/mesa/APKBUILD) a short
  fixed list (`_gallium_drivers`), Buildroot's
  [`mesa3d.mk`](https://gitlab.com/buildroot.org/buildroot/-/blob/master/package/mesa3d/mesa3d.mk)
  makes each driver a Kconfig switch and LLVM follow from llvmpipe, Yocto's
  [`mesa.inc`](https://github.com/openembedded/openembedded-core/blob/master/meta/recipes-graphics/mesa/mesa.inc)
  a `PACKAGECONFIG`, NixOS's
  [`default.nix`](https://github.com/NixOS/nixpkgs/blob/master/pkgs/development/libraries/mesa/default.nix)
  a list (`galliumDrivers`), and freedesktop-sdk, which GNOME OS builds on, a list per architecture in
  [`mesa.yml`](https://gitlab.com/freedesktop-sdk/freedesktop-sdk/-/blob/master/elements/extensions/mesa/mesa.yml).

### The compositor and the shell

How windows are placed, framed and stacked, how a compositor draws a window's frame, whether the
shell's surfaces (panel, dock, launcher, notifications, the lock screen) live inside the compositor
or are clients through layer-shell, and how animations follow the frame clock. Here:
[Graphics](https://github.com/eQuantic/equantic-os/wiki/Graphics#the-compositor).

- Upstream: Smithay's reference compositor, anvil:
  [`anvil/src/shell/xdg.rs`](https://github.com/Smithay/smithay/blob/master/anvil/src/shell/xdg.rs)
  (`new_toplevel`, `move_request`, `resize_request`) and a header bar drawn by the compositor in
  [`anvil/src/shell/ssd.rs`](https://github.com/Smithay/smithay/blob/master/anvil/src/shell/ssd.rs)
  (`HeaderBar`); stacking as the order of a list in
  [`src/desktop/space/mod.rs`](https://github.com/Smithay/smithay/blob/master/src/desktop/space/mod.rs)
  (`map_element`, `raise_element`, `element_under`);
  [layer-shell](https://github.com/Smithay/smithay/blob/master/src/wayland/shell/wlr_layer/mod.rs),
  [xdg-decoration](https://github.com/Smithay/smithay/blob/master/src/wayland/shell/xdg/decoration.rs)
  and the [session lock](https://github.com/Smithay/smithay/blob/master/src/wayland/session_lock/mod.rs)
  (`SessionLockHandler`); [the API documentation](https://smithay.github.io/smithay/smithay/). The
  protocols: [`xdg-shell.xml`](https://gitlab.freedesktop.org/wayland/wayland-protocols/-/blob/main/stable/xdg-shell/xdg-shell.xml),
  [`xdg-decoration-unstable-v1.xml`](https://gitlab.freedesktop.org/wayland/wayland-protocols/-/blob/main/unstable/xdg-decoration/xdg-decoration-unstable-v1.xml),
  [`ext-session-lock-v1.xml`](https://gitlab.freedesktop.org/wayland/wayland-protocols/-/blob/main/staging/ext-session-lock/ext-session-lock-v1.xml),
  and [`wlr-layer-shell-unstable-v1.xml`](https://gitlab.freedesktop.org/wlroots/wlr-protocols/-/blob/master/unstable/wlr-layer-shell-unstable-v1.xml),
  which lives in wlr-protocols; [The Wayland Protocol](https://wayland-book.com/).
- Fedora: GNOME as upstream makes it; its
  [Workstation PRD](https://fedoraproject.org/wiki/Workstation/Workstation_PRD) holds the default
  applications to GNOME's Human Interface Guidelines.
- Debian: a choice of desktops, none redesigned by Debian:
  [DebianDesktop](https://wiki.debian.org/DebianDesktop),
  [the Debian Reference on the GUI](https://www.debian.org/doc/manuals/debian-reference/ch07.en.html).
- Ubuntu: changes GNOME by extension and by theme, not by patching the shell: its dock, a fork of
  [Dash to Dock](https://github.com/ubuntu/dash-to-dock), and [Yaru](https://github.com/ubuntu/yaru).
- GNOME Shell and Mutter: every shell surface is in the compositor's process, in JavaScript over
  Mutter: [`windowManager.js`](https://gitlab.gnome.org/GNOME/gnome-shell/-/blob/main/js/ui/windowManager.js)
  (`_mapWindow`, `_minimizeWindow`: the window animations),
  [`layout.js`](https://gitlab.gnome.org/GNOME/gnome-shell/-/blob/main/js/ui/layout.js)
  (`LayoutManager`, `HotCorner`), [`panel.js`](https://gitlab.gnome.org/GNOME/gnome-shell/-/blob/main/js/ui/panel.js),
  [`dash.js`](https://gitlab.gnome.org/GNOME/gnome-shell/-/blob/main/js/ui/dash.js),
  [`messageTray.js`](https://gitlab.gnome.org/GNOME/gnome-shell/-/blob/main/js/ui/messageTray.js),
  [`unlockDialog.js`](https://gitlab.gnome.org/GNOME/gnome-shell/-/blob/main/js/ui/unlockDialog.js);
  placement in Mutter's [`place.c`](https://gitlab.gnome.org/GNOME/mutter/-/blob/main/src/core/place.c)
  (`meta_window_place`, `find_first_fit`) and stacking in
  [`stack.c`](https://gitlab.gnome.org/GNOME/mutter/-/blob/main/src/core/stack.c); docs:
  [GNOME's HIG](https://developer.gnome.org/hig/).
- KWin: [`window.cpp`](https://invent.kde.org/plasma/kwin/-/blob/master/src/window.cpp)
  (`setMaximize`, `setQuickTileMode`, `applyWindowRules`),
  [`workspace.cpp`](https://invent.kde.org/plasma/kwin/-/blob/master/src/workspace.cpp)
  (`activateWindow`, `clientArea`); decorations as plugins the compositor hosts, in
  [`decorationbridge.cpp`](https://invent.kde.org/plasma/kwin/-/blob/master/src/decorations/decorationbridge.cpp);
  Plasma's panel is a client, through
  [`layershellv1window.cpp`](https://invent.kde.org/plasma/kwin/-/blob/master/src/layershellv1window.cpp);
  animations are effects that hook the paint pass, in
  [`effecthandler.cpp`](https://invent.kde.org/plasma/kwin/-/blob/master/src/effect/effecthandler.cpp)
  (`animationTimeFactor`); docs: [KDE's HIG](https://develop.kde.org/hig/).
- cosmic-comp: [`src/shell/mod.rs`](https://github.com/pop-os/cosmic-comp/blob/master/src/shell/mod.rs)
  (`Shell`, `Workspaces`, `SessionLock`), a header bar drawn by the compositor in
  [`src/shell/element/window.rs`](https://github.com/pop-os/cosmic-comp/blob/master/src/shell/element/window.rs)
  (`CosmicWindow`, `has_ssd`, `SSD_HEIGHT`), floating and tiling layouts in
  [`layout/floating/mod.rs`](https://github.com/pop-os/cosmic-comp/blob/master/src/shell/layout/floating/mod.rs)
  (`snap_to_corner`) and [`layout/tiling/mod.rs`](https://github.com/pop-os/cosmic-comp/blob/master/src/shell/layout/tiling/mod.rs);
  the rest of the shell is separate clients, listed in
  [cosmic-epoch](https://github.com/pop-os/cosmic-epoch), such as
  [cosmic-panel](https://github.com/pop-os/cosmic-panel), a layer-shell client.
- niri: [`src/layout/mod.rs`](https://github.com/niri-wm/niri/blob/main/src/layout/mod.rs),
  [`opening_window.rs`](https://github.com/niri-wm/niri/blob/main/src/layout/opening_window.rs)
  (`OpenAnimation`), and one clock for every animation, which can be slowed down or finished at once,
  in [`src/animation/clock.rs`](https://github.com/niri-wm/niri/blob/main/src/animation/clock.rs)
  (`set_rate`, `set_complete_instantly`) with springs and curves in
  [`src/animation/mod.rs`](https://github.com/niri-wm/niri/blob/main/src/animation/mod.rs); docs:
  [niri's site](https://niri-wm.github.io/niri/).
- wlroots and Sway: the smallest complete compositor,
  [`tinywl.c`](https://gitlab.freedesktop.org/wlroots/wlroots/-/blob/master/tinywl/tinywl.c)
  (`server_new_xdg_toplevel`, `focus_toplevel`, `output_frame`); stacking as tree order in the scene
  graph, [`wlr_scene.c`](https://gitlab.freedesktop.org/wlroots/wlroots/-/blob/master/types/scene/wlr_scene.c)
  (`wlr_scene_output_commit`); Sway's
  [`arrange.c`](https://github.com/swaywm/sway/blob/master/sway/tree/arrange.c) and
  [`layer_shell.c`](https://github.com/swaywm/sway/blob/master/sway/desktop/layer_shell.c)
  (`arrange_layers`).
- macOS, the quality bar: the Human Interface Guidelines on
  [windows](https://developer.apple.com/design/human-interface-guidelines/windows),
  [the menu bar](https://developer.apple.com/design/human-interface-guidelines/the-menu-bar),
  [Dock menus](https://developer.apple.com/design/human-interface-guidelines/dock-menus),
  [notifications](https://developer.apple.com/design/human-interface-guidelines/notifications),
  [materials](https://developer.apple.com/design/human-interface-guidelines/materials),
  [motion](https://developer.apple.com/design/human-interface-guidelines/motion) and
  [designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).
  Its source is closed: what we take from it is what it does, read and measured.

### Input

How a raw evdev device becomes pointer and keyboard events (acceleration, tapping, quirks, layouts,
repeat), where the system's keyboard layout is kept, how keys are remapped, and how text reaches a
client from an on-screen keyboard or an input method. Here:
[Graphics](https://github.com/eQuantic/equantic-os/wiki/Graphics#the-compositor).

- Upstream: libinput's [documentation](https://wayland.freedesktop.org/libinput/doc/latest/), on
  [tapping](https://wayland.freedesktop.org/libinput/doc/latest/tapping.html),
  [pointer acceleration](https://wayland.freedesktop.org/libinput/doc/latest/pointer-acceleration.html)
  and [device quirks](https://wayland.freedesktop.org/libinput/doc/latest/device-quirks.html), with
  [`quirks.c`](https://gitlab.freedesktop.org/libinput/libinput/-/blob/main/src/quirks.c)
  (`quirks_fetch_for_device`) and
  [`evdev-mt-touchpad-tap.c`](https://gitlab.freedesktop.org/libinput/libinput/-/blob/main/src/evdev-mt-touchpad-tap.c);
  xkbcommon's [documentation](https://xkbcommon.org/doc/current/),
  [`introduction-to-xkb.md`](https://github.com/xkbcommon/libxkbcommon/blob/master/doc/introduction-to-xkb.md)
  and [`xkbcommon.h`](https://github.com/xkbcommon/libxkbcommon/blob/master/include/xkbcommon/xkbcommon.h)
  (`xkb_keymap_new_from_names`, `xkb_state_update_key`); Smithay's
  [`KeyboardHandle`](https://github.com/Smithay/smithay/blob/master/src/input/keyboard/mod.rs)
  (`input`, `change_repeat_info`, `cycle_next_layout`), both sides of text input in
  [`text_input`](https://github.com/Smithay/smithay/blob/master/src/wayland/text_input/mod.rs) and
  [`input_method`](https://github.com/Smithay/smithay/blob/master/src/wayland/input_method/mod.rs),
  and anvil's [`input_handler.rs`](https://github.com/Smithay/smithay/blob/master/anvil/src/input_handler.rs);
  the protocols [`text-input-unstable-v3.xml`](https://gitlab.freedesktop.org/wayland/wayland-protocols/-/blob/main/unstable/text-input/text-input-unstable-v3.xml)
  and [`input-method-unstable-v2.xml`](https://gitlab.freedesktop.org/wlroots/wlroots/-/blob/master/protocol/input-method-unstable-v2.xml),
  which lives in wlroots; the system's layout through
  [systemd-localed](https://www.freedesktop.org/software/systemd/man/latest/systemd-localed.service.html)
  and [localectl](https://www.freedesktop.org/software/systemd/man/latest/localectl.html).
- Fedora: made libinput the input stack of Workstation in
  [Fedora 22](https://fedoraproject.org/wiki/Changes/LibinputForXorg), the stack written for Wayland
  and shared by every compositor.
- Debian: one file, `/etc/default/keyboard`, feeds the console and the desktop alike:
  [Keyboard](https://wiki.debian.org/Keyboard), [keyboard(5)](https://manpages.debian.org/unstable/keyboard-configuration/keyboard.5.en.html),
  and [console-setup](https://salsa.debian.org/installer-team/console-setup), the source package.
- Ubuntu: takes Debian's
  [keyboard-configuration](https://packages.ubuntu.com/noble/keyboard-configuration).
- GNOME Shell and Mutter: the on-screen keyboard drawn inside the shell, in
  [`keyboard.js`](https://gitlab.gnome.org/GNOME/gnome-shell/-/blob/main/js/ui/keyboard.js)
  (`KeyboardManager`, `EmojiPager`), its bridge to input methods in
  [`inputMethod.js`](https://gitlab.gnome.org/GNOME/gnome-shell/-/blob/main/js/misc/inputMethod.js),
  and layout switching in
  [`status/keyboard.js`](https://gitlab.gnome.org/GNOME/gnome-shell/-/blob/main/js/ui/status/keyboard.js)
  (`InputSourceManager`); input on its own thread in Mutter's
  [`meta-seat-impl.c`](https://gitlab.gnome.org/GNOME/mutter/-/blob/main/src/backends/native/meta-seat-impl.c),
  and settings mapped onto libinput in
  [`meta-input-settings.c`](https://gitlab.gnome.org/GNOME/mutter/-/blob/main/src/backends/meta-input-settings.c).
- Phosh's on-screen keyboard is a separate client that speaks input-method-v2:
  [Squeekboard](https://gitlab.gnome.org/World/Phosh/squeekboard/-/blob/main/src/imservice.rs).
  KWin's side of input methods is
  [`inputmethod.cpp`](https://invent.kde.org/plasma/kwin/-/blob/master/src/inputmethod.cpp)
  (`commitString`, `forwardKeySym`).
- cosmic-comp: [`src/input/mod.rs`](https://github.com/pop-os/cosmic-comp/blob/master/src/input/mod.rs)
  (`process_input_event`, `filter_keyboard_input`). niri:
  [`src/input/mod.rs`](https://github.com/niri-wm/niri/blob/main/src/input/mod.rs)
  (`should_intercept_key`, `apply_libinput_settings`: libinput's settings come from its
  configuration file).
- Key remapping below every compositor: keyd grabs the evdev device and writes through uinput, in
  [`src/keyboard.c`](https://github.com/rvaiya/keyd/blob/master/src/keyboard.c) (`process_event`,
  `activate_layer`) and [`docs/DESIGN.md`](https://github.com/rvaiya/keyd/blob/master/docs/DESIGN.md);
  input-remapper does the same with a window, in
  [`injector.py`](https://github.com/sezanzeb/input-remapper/blob/main/inputremapper/injection/injector.py).

### Accessibility

How someone who cannot see the screen, hear the system, or use a keyboard and pointer as they come
uses the system: which screen reader, how it gets keys on Wayland, where zoom, colour filters and the
keyboard filters run, how apps learn about contrast and motion, and what works before anyone signs
in. Here: nothing is built yet; the design is in `design/canvas` (boards 46 to 50).

- Upstream: the accessibility bus is at-spi2-core; its launcher exposes `org.a11y.Status`
  (`IsEnabled`, `ScreenReaderEnabled`), which a settings switch flips, in
  [`bus/at-spi-bus-launcher.c`](https://gitlab.gnome.org/GNOME/at-spi2-core/-/blob/main/bus/at-spi-bus-launcher.c)
  (`handle_set_property`). Since 2.56 ([NEWS](https://gitlab.gnome.org/GNOME/at-spi2-core/-/blob/main/NEWS))
  a screen reader on Wayland gets keys from the compositor through `org.freedesktop.a11y.KeyboardMonitor`,
  and since 2.60 the pointer through `org.freedesktop.a11y.PointerLocator`; the interface is defined in
  Mutter's [`org.freedesktop.a11y.xml`](https://gitlab.gnome.org/GNOME/mutter/-/blob/main/data/dbus-interfaces/org.freedesktop.a11y.xml)
  (`GrabKeyboard`, `WatchKeyboard`, `SetKeyGrabs`, the `KeyEvent` signal, `QueryPointer`), and the
  client side is at-spi2-core's
  [`atspi-device-a11y-manager.c`](https://gitlab.gnome.org/GNOME/at-spi2-core/-/blob/main/atspi/atspi-device-a11y-manager.c)
  (`refresh_grabs`). Orca, the one screen reader, asks for it in
  [`ax_device_manager.py`](https://gitlab.gnome.org/GNOME/orca/-/blob/main/src/orca/ax_device_manager.py)
  (`AXDeviceManager.activate`, `add_key_grab`). Speech goes through
  [Speech Dispatcher](https://github.com/brailcom/speechd) (clients speak SSIP over a socket) to
  [eSpeak NG](https://github.com/espeak-ng/espeak-ng), braille through
  [BRLTTY](https://github.com/brltty/brltty). Apps learn contrast and reduced motion from the
  Settings portal, [`org.freedesktop.portal.Settings.xml`](https://github.com/flatpak/xdg-desktop-portal/blob/main/data/org.freedesktop.portal.Settings.xml)
  (`org.freedesktop.appearance` `contrast`, stable in 1.20; `reduced-motion`, added in 1.21 and
  stable in 1.22), and a backend maps them in xdg-desktop-portal-gnome's
  [`settings.c`](https://gitlab.gnome.org/GNOME/xdg-desktop-portal-gnome/-/blob/main/src/settings.c)
  (`get_contrast_value`, `get_reduced_motion_value`). The compositor draws a named pointer for every
  client with [cursor-shape-v1](https://gitlab.freedesktop.org/wayland/wayland-protocols/-/blob/main/staging/cursor-shape/cursor-shape-v1.xml),
  which Smithay implements in [`cursor_shape.rs`](https://github.com/Smithay/smithay/blob/master/src/wayland/cursor_shape.rs)
  (`CursorShapeManagerState::new`).
- Fedora: Workstation's environment in
  [comps](https://forge.fedoraproject.org/releng/fedora-comps/src/branch/main/comps-f45.xml.in)
  includes the `desktop-accessibility` group by default (at-spi2-core, Orca, Speech Dispatcher,
  BRLTTY), and [speech-dispatcher.spec](https://src.fedoraproject.org/rpms/speech-dispatcher/blob/rawhide/f/speech-dispatcher.spec)
  pulls in eSpeak NG.
- Debian: the installer speaks when `s` is typed at the boot menu, finds USB braille displays, and
  has a dark theme and zoom, in the
  [Installation Guide, 5.2](https://www.debian.org/releases/stable/amd64/ch05s02.en.html).
- Ubuntu: ships Orca and BRLTTY enabled and describes the stack in
  [Accessibility stack](https://ubuntu.com/desktop/docs/en/latest/explanation/accessibility-stack/).
- GNOME: the settings panel, still in `panels/universal-access`, groups Seeing, Hearing, Typing,
  Pointing and Clicking and Zoom in
  [`cc-ua-panel.blp`](https://gitlab.gnome.org/GNOME/gnome-control-center/-/blob/main/panels/universal-access/cc-ua-panel.blp);
  the keyboard filters live in Mutter's
  [`meta-keyboard-a11y.c`](https://gitlab.gnome.org/GNOME/mutter/-/blob/main/src/backends/native/meta-keyboard-a11y.c)
  (`start_slow_keys`, `debounce_key`, `handle_stickykeys_press`, `handle_mousekeys_press`), the
  keyboard monitor in [`meta-a11y-manager.c`](https://gitlab.gnome.org/GNOME/mutter/-/blob/main/src/backends/meta-a11y-manager.c)
  (`handle_set_key_grabs`, `check_access`, which lets only the owner of
  `org.gnome.Orca.KeyboardMonitor` grab), the magnifier in the shell's
  [`magnifier.js`](https://gitlab.gnome.org/GNOME/gnome-shell/-/blob/main/js/ui/magnifier.js)
  (`Magnifier`, `ZoomRegion`), and since GNOME 49 the login screen's accessibility menu in
  [`loginDialog.js`](https://gitlab.gnome.org/GNOME/gnome-shell/-/blob/main/js/gdm/loginDialog.js)
  (`A11yMenuButton`), with the toggles of
  [`status/accessibility.js`](https://gitlab.gnome.org/GNOME/gnome-shell/-/blob/main/js/ui/status/accessibility.js).
- KDE: the settings module is
  [`kcms/access`](https://invent.kde.org/plasma/plasma-desktop/-/blob/master/kcms/access/ui/main.qml);
  KWin runs each feature as a plugin in [`src/plugins`](https://invent.kde.org/plasma/kwin/-/tree/master/src/plugins):
  sticky and bounce keys (6.0), mouse keys (6.4), slow keys (6.6), dwell click (6.8), colour-blindness
  correction (`ColorBlindnessCorrectionEffect`), zoom with caret tracking and shake cursor; the
  keyboard monitor is [`a11ymanager.cpp`](https://invent.kde.org/plasma/kwin/-/blob/master/src/a11ymanager.cpp)
  (`A11yManager::SetKeyGrabs`, `checkPermission`).
- cosmic-comp, on Smithay as ours is: the keyboard monitor in
  [`a11y_keyboard_monitor.rs`](https://github.com/pop-os/cosmic-comp/blob/master/src/dbus/a11y_keyboard_monitor.rs)
  (`key_event`, `check_sender_allowed`), zoom in [`zoom.rs`](https://github.com/pop-os/cosmic-comp/blob/master/src/shell/zoom.rs)
  (`update_focal_point`), invert and greyscale or daltonize filters as one post-process pass in
  [`render/mod.rs`](https://github.com/pop-os/cosmic-comp/blob/master/src/backend/render/mod.rs), set
  from its settings over its own protocol,
  [`protocols/a11y.rs`](https://github.com/pop-os/cosmic-comp/blob/master/src/wayland/protocols/a11y.rs).
  niri: the keyboard monitor and pointer locator in
  [`freedesktop_a11y.rs`](https://github.com/niri-wm/niri/blob/main/src/dbus/freedesktop_a11y.rs),
  and its own UI exposed through [AccessKit](https://github.com/AccessKit/accesskit) (MIT or
  Apache-2.0) in [`a11y.rs`](https://github.com/niri-wm/niri/blob/main/src/a11y.rs)
  (`refresh_a11y`); [its wiki](https://github.com/niri-wm/niri/blob/main/docs/wiki/Accessibility.md)
  says it has no zoom yet.
- Live captions: [LiveCaptions](https://github.com/abb128/LiveCaptions) shows that local recognition
  runs on a CPU, in English only; no Linux desktop has it built in.

### Text and fonts

How text becomes positioned glyphs (shaping, bidirectional text, fallback, rasterising), and how a
system chooses and ships its fonts. Here:
[Graphics](https://github.com/eQuantic/equantic-os/wiki/Graphics#text).

- Upstream, which is what the compositor uses: cosmic-text, shaping in
  [`shape.rs`](https://github.com/pop-os/cosmic-text/blob/main/src/shape.rs) (`ShapeLine`,
  `shape_fallback`: a run is shaped again with the next font when a glyph is missing), the fallback
  lists in [`font/fallback/mod.rs`](https://github.com/pop-os/cosmic-text/blob/main/src/font/fallback/mod.rs)
  (`script_fallback`) and [`unix.rs`](https://github.com/pop-os/cosmic-text/blob/main/src/font/fallback/unix.rs),
  [`FontSystem`](https://github.com/pop-os/cosmic-text/blob/main/src/font/system.rs)
  (`get_font_matches`), [`Buffer`](https://github.com/pop-os/cosmic-text/blob/main/src/buffer.rs)
  (`layout_runs`) and rasterising with swash in
  [`swash.rs`](https://github.com/pop-os/cosmic-text/blob/main/src/swash.rs) (`SwashCache`); docs:
  [cosmic_text](https://docs.rs/cosmic-text/latest/cosmic_text/), [swash](https://docs.rs/swash/latest/swash/),
  [Inter](https://rsms.me/inter/) and its [source](https://github.com/rsms/inter). The rest of the
  stack: the [HarfBuzz manual](https://harfbuzz.github.io/),
  [FreeType's documentation](https://freetype.org/freetype2/docs/documentation.html) and
  [fontconfig's user guide](https://www.freedesktop.org/software/fontconfig/fontconfig-user.html).
- Fedora: a font is a package that ships a fontconfig rule, in its
  [fonts policy](https://docs.fedoraproject.org/en-US/packaging-guidelines/FontsPolicy/); a change of
  default fonts is a change proposal, as
  [Noto CJK variable fonts](https://fedoraproject.org/wiki/Changes/Noto_CJK_Variable_Fonts).
- Debian: [Fonts](https://wiki.debian.org/Fonts).
- Ubuntu: its own typeface, [Ubuntu Sans](https://github.com/canonical/Ubuntu-Sans-fonts).
- GNOME: Pango, shaping in [`shape.c`](https://gitlab.gnome.org/GNOME/pango/-/blob/main/pango/shape.c)
  (`pango_shape`) and the font chosen through fontconfig in
  [`pangofc-fontmap.c`](https://gitlab.gnome.org/GNOME/pango/-/blob/main/pango/pangofc-fontmap.c);
  docs: [Pango](https://docs.gtk.org/Pango/).
- COSMIC: the compositor's own text goes through cosmic-text, as ours does; see its
  [`Cargo.toml`](https://github.com/pop-os/cosmic-comp/blob/master/Cargo.toml).
- macOS, the quality bar: [typography](https://developer.apple.com/design/human-interface-guidelines/typography).

### Sessions and login

Who starts a user's session and who owns the devices (the GPU, the input) while it is in front, how
a greeter hands over to the session, how PAM is configured and by whom, how a lock screen cannot be
bypassed, and which D-Bus carries it all. Here: the compositor runs in a logind session opened
through PAM, takes its devices through libseat's logind backend, over dbus-broker's system bus; there
is no greeter or lock screen yet ([Graphics](https://github.com/eQuantic/equantic-os/wiki/Graphics#the-compositor)).

- Upstream: logind hands a device to the session in front and pauses it on a switch, in
  [`logind-session-device.c`](https://github.com/systemd/systemd/blob/main/src/login/logind-session-device.c)
  (`session_device_pause_all`, `session_device_resume_all`), through the methods a compositor calls in
  [`logind-session-dbus.c`](https://github.com/systemd/systemd/blob/main/src/login/logind-session-dbus.c)
  (`method_take_control`, `method_take_device`); a login becomes a logind session through PAM, in
  [`pam_systemd.c`](https://github.com/systemd/systemd/blob/main/src/login/pam_systemd.c)
  (`pam_sm_open_session`); docs:
  [systemd-logind.service(8)](https://www.freedesktop.org/software/systemd/man/latest/systemd-logind.service.html),
  [org.freedesktop.login1(5)](https://www.freedesktop.org/software/systemd/man/latest/org.freedesktop.login1.html),
  [pam_systemd(8)](https://www.freedesktop.org/software/systemd/man/latest/pam_systemd.html),
  [writing display managers](https://systemd.io/WRITING_DISPLAY_MANAGERS/),
  [writing desktop environments](https://systemd.io/WRITING_DESKTOP_ENVIRONMENTS/),
  [home directories](https://systemd.io/HOME_DIRECTORY/). libseat speaks to logind or to seatd alike,
  in [`libseat.c`](https://git.sr.ht/~kennylevinsen/seatd/blob/master/libseat/libseat.c)
  (`libseat_open_seat`) and [`backend/logind.c`](https://git.sr.ht/~kennylevinsen/seatd/blob/master/libseat/backend/logind.c),
  and Smithay wraps it in [`session/libseat.rs`](https://github.com/Smithay/smithay/blob/master/src/backend/session/libseat.rs)
  (`LibSeatSession`). The lock: [`ext-session-lock-v1.xml`](https://gitlab.freedesktop.org/wayland/wayland-protocols/-/blob/main/staging/ext-session-lock/ext-session-lock-v1.xml)
  (`locked` only once every output shows a locked frame; when the locker dies, the session stays
  locked) and Smithay's [`session_lock`](https://github.com/Smithay/smithay/blob/master/src/wayland/session_lock/mod.rs)
  (`SessionLockHandler`). A greeter that is a client: greetd's
  [`greetd_ipc`](https://github.com/kennylevinsen/greetd/blob/master/greetd_ipc/src/lib.rs)
  (`CreateSession`, `StartSession`), with PAM in a forked worker in
  [`worker.rs`](https://github.com/kennylevinsen/greetd/blob/master/greetd/src/session/worker.rs)
  (GitHub mirrors the canonical repository on sr.ht). PAM itself:
  [`pam_handlers.c`](https://github.com/linux-pam/linux-pam/blob/master/libpam/pam_handlers.c)
  (`_pam_init_handlers`), [pam.conf(5)](https://man7.org/linux/man-pages/man5/pam.conf.5.html). D-Bus:
  dbus-broker's [`driver.c`](https://github.com/bus1/dbus-broker/blob/main/src/bus/driver.c)
  (`driver_dispatch`) and [`launcher.c`](https://github.com/bus1/dbus-broker/blob/main/src/launch/launcher.c),
  the reference daemon's [`bus/driver.c`](https://gitlab.freedesktop.org/dbus/dbus/-/blob/main/bus/driver.c),
  and the [D-Bus specification](https://dbus.freedesktop.org/doc/dbus-specification.html).
- Fedora: dbus-broker by default since
  [Fedora 29](https://fedoraproject.org/wiki/Changes/DbusBrokerAsTheDefaultDbusImplementation); PAM's
  shared files owned by authselect since [Fedora 28](https://fedoraproject.org/wiki/Changes/AuthselectAsDefault),
  from templates such as [`profiles/sssd/system-auth`](https://github.com/authselect/authselect/blob/master/profiles/sssd/system-auth)
  (`with-systemd-homed`, `with-fingerprint`), applied by
  [`authselect.c`](https://github.com/authselect/authselect/blob/master/src/lib/authselect.c)
  (`authselect_activate`); each service's own PAM file shipped by its package in `/usr/lib/pam.d`, as
  [`gdm.spec`](https://src.fedoraproject.org/rpms/gdm/blob/rawhide/f/gdm.spec) does.
- Debian: each package drops a snippet and
  [`pam-auth-update`](https://salsa.debian.org/vorlon/pam/-/blob/master/debian/local/pam-auth-update)
  (`merge_one_line`, `write_profiles`) writes the `common-*` files again, as systemd's
  [`pam-configs/systemd`](https://salsa.debian.org/systemd-team/systemd/-/blob/deb/main/debian/extra/pam-configs/systemd)
  shows.
- Ubuntu: Debian's PAM and GDM. Its own defaults could not be read: git.launchpad.net refuses
  automated clients, so the [package page](https://launchpad.net/ubuntu/+source/gdm3) is all that is
  linked.
- GNOME: GDM runs PAM in a session worker, in
  [`gdm-session-worker.c`](https://gitlab.gnome.org/GNOME/gdm/-/blob/main/daemon/gdm-session-worker.c)
  (`gdm_session_worker_authenticate_user`, `gdm_session_worker_open_session`); the lock is inside the
  shell's process, [`screenShield.js`](https://gitlab.gnome.org/GNOME/gnome-shell/-/blob/main/js/ui/screenShield.js)
  with [`userVerifier.js`](https://gitlab.gnome.org/GNOME/gnome-shell/-/blob/main/js/gdm/userVerifier.js)
  shared by login and unlock; Mutter takes devices from logind directly, in
  [`meta-device-pool.c`](https://gitlab.gnome.org/GNOME/mutter/-/blob/main/src/backends/native/meta-device-pool.c)
  (`take_device`). GNOME OS's own stack:
  [`gdm-password.pam`](https://gitlab.gnome.org/GNOME/gnome-build-meta/-/blob/master/files/gdm/gdm-password.pam).
- KDE: [`ksldapp.cpp`](https://invent.kde.org/plasma/kscreenlocker/-/blob/master/ksldapp.cpp)
  (`KSldApp::lock`, `doUnlock`); KWin's lock surface is a protocol of KDE's own,
  [`lockscreen_overlay_v1.cpp`](https://invent.kde.org/plasma/kwin/-/blob/master/src/wayland/lockscreen_overlay_v1.cpp),
  not ext-session-lock; SDDM's [`PamBackend.cpp`](https://github.com/sddm/sddm/blob/develop/src/helper/backend/PamBackend.cpp).
- COSMIC: the compositor's [`session_lock.rs`](https://github.com/pop-os/cosmic-comp/blob/master/src/wayland/handlers/session_lock.rs),
  and a greeter that runs PAM and is a session-lock client, in
  [`locker.rs`](https://github.com/pop-os/cosmic-greeter/blob/master/src/locker.rs) (`pam_thread`),
  started inside its own compositor by
  [`cosmic-greeter-start.sh`](https://github.com/pop-os/cosmic-greeter/blob/master/cosmic-greeter-start.sh).
- niri: a lock that waits, with a deadline, for every output's lock surface before it confirms, in
  [`src/niri.rs`](https://github.com/niri-wm/niri/blob/main/src/niri.rs) (`LockState`).
  wlroots and Sway: [`session.c`](https://gitlab.freedesktop.org/wlroots/wlroots/-/blob/master/backend/session/session.c)
  (`wlr_session_create`), [`sway/lock.c`](https://github.com/swaywm/sway/blob/master/sway/lock.c)
  (`handle_abandon`) and swaylock's [`pam.c`](https://github.com/swaywm/swaylock/blob/master/pam.c).
- NixOS: `/etc/pam.d` generated from options with an order per rule, in
  [`pam.nix`](https://github.com/NixOS/nixpkgs/blob/master/nixos/modules/security/pam.nix), and the
  D-Bus implementation a choice, in [`dbus.nix`](https://github.com/NixOS/nixpkgs/blob/master/nixos/modules/services/system/dbus.nix)
  (`implementation`).
- ChromeOS: no PAM and no logind; the browser is the shell and `session_manager` owns it, in
  [`login_manager/README.md`](https://chromium.googlesource.com/chromiumos/platform2/+/HEAD/login_manager/README.md)
  and [`session_manager_impl.cc`](https://chromium.googlesource.com/chromiumos/platform2/+/HEAD/login_manager/session_manager_impl.cc)
  (`StartSession`, `LockScreen`).
- macOS, the quality bar: the [Apple Platform Security guide](https://support.apple.com/guide/security/welcome/web)
  on [FileVault](https://support.apple.com/guide/security/volume-encryption-with-filevault-sec4c6dc1b6e/web)
  and on [passwords and biometrics](https://support.apple.com/guide/security/optic-face-touch-passcodes-passwords-sec9479035f1/web);
  the HIG on [managing accounts](https://developer.apple.com/design/human-interface-guidelines/managing-accounts).

### First boot and installation

What the image does on its very first boot (the machine ID, keys, partitions, the first user), how a
person is welcomed, and how the system gets onto a disk. Here:
[Boot process](https://github.com/eQuantic/equantic-os/wiki/BootProcess#first-boot).

- Upstream: [`firstboot.c`](https://github.com/systemd/systemd/blob/main/src/firstboot/firstboot.c)
  (`process_locale`, `process_keymap`, `process_timezone`, `process_machine_id`: each skipped when it
  already exists), the first user from [`homectl.c`](https://github.com/systemd/systemd/blob/main/src/home/homectl.c)
  (`verb_firstboot`), and the disk laid out by [`repart.c`](https://github.com/systemd/systemd/blob/main/src/repart/repart.c)
  (`context_write_partition_table`); docs: [building images](https://systemd.io/BUILDING_IMAGES/),
  [systemd-firstboot(1)](https://www.freedesktop.org/software/systemd/man/latest/systemd-firstboot.html),
  [machine-id(5)](https://www.freedesktop.org/software/systemd/man/latest/machine-id.html),
  [credentials](https://systemd.io/CREDENTIALS/), [homectl(1)](https://www.freedesktop.org/software/systemd/man/latest/homectl.html).
- Fedora: Anaconda, one D-Bus service per concern (storage, network, users, timezone), started by
  [`boss.py`](https://github.com/rhinstaller/anaconda/blob/main/pyanaconda/modules/boss/boss.py) in
  [`pyanaconda/modules`](https://github.com/rhinstaller/anaconda/tree/main/pyanaconda/modules), with a
  web interface in [anaconda-webui](https://github.com/rhinstaller/anaconda-webui/tree/main/src);
  docs: [Anaconda](https://anaconda-installer.readthedocs.io/en/latest/). The first user in GNOME's
  initial setup, which Fedora ships
  ([`gnome-initial-setup.spec`](https://src.fedoraproject.org/rpms/gnome-initial-setup/blob/rawhide/f/gnome-initial-setup.spec)).
  CoreOS has no one to ask: Ignition applies a configuration once, from the initrd, in
  [`engine.go`](https://github.com/coreos/ignition/blob/main/internal/exec/engine.go) (`acquireConfig`)
  and its [stages](https://github.com/coreos/ignition/tree/main/internal/exec/stages); docs:
  [producing an Ignition config](https://docs.fedoraproject.org/en-US/fedora-coreos/producing-ign/).
  bootc installs a container image onto a disk, in
  [`install.rs`](https://github.com/bootc-dev/bootc/blob/main/crates/lib/src/install.rs)
  (`install_to_disk`); docs: [bootc install](https://bootc.dev/bootc/bootc-installation.7.html).
- Debian: debian-installer, small components such as
  [`partman-base`](https://salsa.debian.org/installer-team/partman-base),
  [`user-setup`](https://salsa.debian.org/installer-team/user-setup) and
  [`preseed`](https://salsa.debian.org/installer-team/preseed), built into media by
  [`debian-installer`](https://salsa.debian.org/installer-team/debian-installer); docs:
  [the installation guide](https://www.debian.org/releases/stable/installmanual),
  [preseeding](https://wiki.debian.org/DebianInstaller/Preseed).
- Ubuntu: the desktop's installer and first-boot setup in Flutter,
  [ubuntu-desktop-provision](https://github.com/canonical/ubuntu-desktop-provision), with
  [`ubuntu_bootstrap`](https://github.com/canonical/ubuntu-desktop-provision/tree/main/apps/ubuntu_bootstrap)
  and [`ubuntu_init`](https://github.com/canonical/ubuntu-desktop-provision/tree/main/apps/ubuntu_init),
  the user created through AccountsService in
  [`user.go`](https://github.com/canonical/ubuntu-desktop-provision/blob/main/provd/internal/services/user/user.go)
  (`CreateUser`); the server's Subiquity, whose
  [`DESIGN.md`](https://github.com/canonical/subiquity/blob/main/DESIGN.md) keeps the interface from
  ever blocking; cloud-init's [boot stages](https://docs.cloud-init.io/en/latest/explanation/boot.html).
  Ubuntu Core: [how installation works](https://documentation.ubuntu.com/core/explanation/how-installation-works/),
  and an initramfs that picks install, recover or run mode, in snap-bootstrap's
  [`README.md`](https://github.com/canonical/snapd/blob/master/cmd/snap-bootstrap/README.md).
- GNOME OS: boot the image, create a user in initial setup, then install from the running system,
  as [`docs/install.md`](https://gitlab.gnome.org/GNOME/gnome-build-meta/-/blob/master/docs/install.md)
  says; the installer writes a `repart.d` for the target, with or without a TPM, in
  [`proto-installer/daemon/main.rs`](https://gitlab.gnome.org/GNOME/gnome-build-meta/-/blob/master/files/gnomeos/live/proto-installer/daemon/main.rs)
  (`write_repart_d`), and the initrd runs systemd-repart, in
  [`50-repart/gnomeos.conf`](https://gitlab.gnome.org/GNOME/gnome-build-meta/-/blob/master/files/gnomeos/generate-initramfs/modules/50-repart/gnomeos.conf).
  GNOME's onboarding: [`gnome-initial-setup.c`](https://gitlab.gnome.org/GNOME/gnome-initial-setup/-/blob/main/gnome-initial-setup/gnome-initial-setup.c)
  and its [`pages/`](https://gitlab.gnome.org/GNOME/gnome-initial-setup/-/tree/main/gnome-initial-setup/pages),
  started by GDM in [`gdm-display.c`](https://gitlab.gnome.org/GNOME/gdm/-/blob/main/daemon/gdm-display.c)
  (`wants_initial_setup`).
- ChromeOS: [`chromeos-install.sh`](https://chromium.googlesource.com/chromiumos/platform2/+/HEAD/installer/chromeos-install.sh)
  and the post-install step every update also runs,
  [`chromeos_postinst.cc`](https://chromium.googlesource.com/chromiumos/platform2/+/HEAD/installer/chromeos_postinst.cc);
  docs: [the disk format](https://chromium.googlesource.com/chromiumos/docs/+/HEAD/disk_format.md).
- Arch: [archinstall's `installer.py`](https://github.com/archlinux/archinstall/blob/master/archinstall/lib/installer.py)
  (`minimal_installation`); the [installation guide](https://wiki.archlinux.org/title/Installation_guide).
  NixOS: [`tools.nix`](https://github.com/NixOS/nixpkgs/blob/master/nixos/modules/installer/tools/tools.nix)
  (`nixos-install`) and systemd-repart as an option in
  [`repart.nix`](https://github.com/NixOS/nixpkgs/blob/master/nixos/modules/system/boot/systemd/repart.nix).
  Alpine: one script that calls the others,
  [`setup-alpine.in`](https://gitlab.alpinelinux.org/alpine/alpine-conf/-/blob/master/setup-alpine.in).
- macOS, the quality bar: the HIG on [onboarding](https://developer.apple.com/design/human-interface-guidelines/onboarding).

### Images and the photo library

How a picture is decoded without trusting it, where thumbnails live, what indexes a photo's date and
place, how a camera or a phone is read, how places get their names and maps their tiles, and where
edits and faces are kept. Here: nothing is built yet; the design is in `design/canvas` (boards 51
to 55).

- Upstream: [glycin](https://gitlab.gnome.org/GNOME/glycin) decodes each format in its own
  sandboxed process (`bwrap` with seccomp and no network, or `flatpak-spawn --sandbox`), handing
  pixels back in a sealed memfd, in `glycin-core/src/sandbox.rs` (`Sandbox::spawn`); its C API is
  `gly_loader_new` and `gly_loader_load`. Thumbnails follow the
  [Thumbnail Managing Standard](https://specifications.freedesktop.org/thumbnail/latest/directory.html)
  (`$XDG_CACHE_HOME/thumbnails`, 128 to 1024 px, named from the MD5 of the file's URI, failures under
  `fail/`). [LocalSearch](https://gitlab.gnome.org/GNOME/localsearch) already extracts EXIF, XMP and GPS
  in `src/extractor/tracker-extract-jpeg.c` and `src/extractor/utils/tracker-exif.c`
  (`tracker_exif_new_from_metadata`), and answers SPARQL. Cameras and phones are read by
  [libgphoto2](https://github.com/gphoto/libgphoto2) (PTP, `gp_camera_file_get`) and
  [libmtp](https://github.com/libmtp/libmtp) (`LIBMTP_Get_File_To_File`), which gvfs wraps in
  `daemon/gvfsbackendgphoto2.c` and `daemon/gvfsbackendmtp.c`. Maps: libshumate draws from
  OpenStreetMap's tile server by default, and its
  [tile usage policy](https://operations.osmfoundation.org/policies/tiles/) forbids bulk and offline
  use and asks each app for its own source.
- Fedora: Loupe has been Workstation's image viewer since
  [Fedora 39](https://fedoramagazine.org/whats-new-fedora-workstation-39/), and no photo manager is
  installed by default ([comps](https://forge.fedoraproject.org/releng/fedora-comps/raw/branch/main/comps-f45.xml.in)).
- Ubuntu: moved its image viewer from Eye of GNOME to Loupe in
  [25.10](https://discourse.ubuntu.com/t/questing-quokka-release-notes/59220).
- GNOME: [Loupe](https://gitlab.gnome.org/GNOME/loupe) is a viewer with no library, with cropping since
  48 (`src/widgets/edit/crop.rs`), and names a photo's place offline with libgweather's nearest city
  in `src/metadata.rs` (`gps_location_place`). [GNOME Photos](https://gitlab.gnome.org/Archive/gnome-photos)
  built its library on the desktop index and kept non-destructive GEGL edits in a sidecar
  (`photos_local_item_get_pipeline_path`); it left the core apps in
  [GNOME 45](https://blogs.gnome.org/mcatanzaro/2023/08/17/gnome-45-core-apps-update/) and is archived.
- KDE: [Koko](https://invent.kde.org/graphics/koko) groups by time and by place and names places from
  GeoNames with a k-d tree in `src/reversegeocoder.cpp` (`ReverseGeoCoder::init`);
  [digiKam](https://invent.kde.org/graphics/digikam) recognises faces with small OpenCV DNN models,
  listed in `core/data/dnnmodels/dnnmodels.conf` and downloaded on first use.
- [Shotwell](https://gitlab.gnome.org/GNOME/shotwell) keeps events and edits in its database and runs
  face recognition out of process over D-Bus (`subprojects/shotwell-facedetect`);
  [Fotema](https://github.com/blissd/fotema), a GNOME-style gallery on glycin, finds faces on the
  computer in `core/src/machine_learning/face_extractor.rs` (`FaceExtractor`).
- [Immich](https://github.com/immich-app/immich), self-hosted (AGPL-3.0), clusters faces as they
  arrive ([facial recognition](https://docs.immich.app/features/facial-recognition)), searches by
  meaning, names places from GeoNames on the server
  ([reverse geocoding](https://docs.immich.app/features/reverse-geocoding)) and serves its own map tiles.

### App icons

What an app icon is drawn as, how a theme finds it, how its one-colour version is recoloured, and
what the apps people install already ship. Here: nothing is built yet; the design is in
`design/canvas` (boards 43 to 45, and the style study on boards 56 and 57).

- Upstream: the [Icon Theme Specification](https://specifications.freedesktop.org/icon-theme/latest/)
  looks an icon up by name in folders by size, through a chain of themes that ends in hicolor, and
  marks a one-colour icon with a `-symbolic` suffix. It has no dark or tinted version of a full-colour
  icon; a `-dark` lookup was only proposed, in
  [libadwaita#189](https://gitlab.gnome.org/GNOME/libadwaita/-/issues/189). GTK 4 tells a symbolic
  icon by that suffix in `gtk/gtkicontheme.c` (`icon_name_is_symbolic`, which also takes
  `-symbolic-ltr` and `-symbolic-rtl`) and recolours it through `GtkSymbolicPaintable` in
  `gtk/gtkiconpaintable.c` (`gtk_icon_paintable_snapshot_symbolic`).
- Fedora and Ubuntu: Workstation shows Adwaita's icons and Ubuntu its own Yaru theme, both over
  hicolor, so an app's own icon shows wherever the theme has none.
- GNOME: the [HIG's app icons](https://developer.gnome.org/hig/guidelines/app-icons.html) are drawn
  in 128 px without filling it, as simple geometric objects that are not flat (a top and a front, the
  front darker), lit from directly above, with no shadow outside the silhouette, from a base palette,
  and every app also ships a symbolic icon.
- KDE: [colourful icons](https://develop.kde.org/hig/icons/colorful/) are never flat (elevation,
  shadows, lighting), with 48 px as the baseline for an app icon. A monochrome Breeze icon embeds a
  stylesheet with the id `current-color-scheme` whose `.ColorScheme-Text` class paints
  `currentColor`, which KDE's icon loader rewrites with the colour scheme, as in
  `icons/actions/16/edit-copy.svg` in [breeze-icons](https://invent.kde.org/frameworks/breeze-icons).
- Flathub: the
  [quality guidelines](https://docs.flathub.org/docs/for-app-authors/metainfo-guidelines/quality-guidelines)
  ask for a square SVG or a 256 px PNG that works on light and dark backgrounds and reads small, with
  no baked-in shadow or glow, in line with contemporary styles (GNOME's and KDE's are named); a custom
  style may sit inside a square or a circle. The [linter](https://docs.flathub.org/docs/for-app-authors/linter)
  fails a build without the icon sizes it needs (`appstream-missing-icon-file`).
- elementary OS: its [iconography](https://docs.elementary.io/hig/reference/iconography) draws six
  sizes from 16 to 128, each for the size it is seen at, with a 1 px outline 30 % darker than the
  icon's colour, and light and shadow where a part is inset or raised.
- Apple: the [HIG's app icons](https://developer.apple.com/design/human-interface-guidelines/app-icons)
  are a background and foreground layers that take Liquid Glass's highlights and translucency, in
  default, dark, clear and tinted appearances that the system generates when an app supplies none.
  macOS 26 fits every app icon to one rounded square and shrinks one of another shape onto a grey one;
  [Rogue Amoeba](https://weblog.rogueamoeba.com/2026/06/26/free-the-icons/) and
  [TidBITS](https://tidbits.com/2025/11/05/tahoes-terrible-icons-another-take/) report icons that are
  harder to tell apart, with colour left as the main cue.
- Google: [adaptive icons](https://developer.android.com/develop/ui/views/launch/icon_design_adaptive)
  are a background and a foreground of 108 dp, masked to 72 with 66 safe, and a monochrome layer for
  themed icons since Android 13, themed automatically since Android 16 QPR 2.
- File managers, for Acervo's icon (board 58): GNOME's Files draws a blue filing cabinet of three
  closed drawers seen straight on (`data/icons/hicolor/scalable/apps/org.gnome.Nautilus.svg` in
  [nautilus](https://gitlab.gnome.org/GNOME/nautilus)); KDE's Dolphin takes Breeze's
  `system-file-manager`, a blue folder open on a white sheet (`icons/apps/48/system-file-manager.svg`
  in [breeze-icons](https://invent.kde.org/frameworks/breeze-icons)); elementary's Files a blue folder
  with a magnifier (`apps/128/system-file-manager.svg` in [icons](https://github.com/elementary/icons));
  Windows' File Explorer a yellow folder; Finder a face.
- Calculators, for Calculator's icon (board 59): macOS 27 ships a dark calculator with a display
  and round keys, its operator column orange, on a light grey plate (`AppIcon.icns` in
  `/System/Applications/Calculator.app`, looked at on macOS 27.2); GNOME's Calculator draws a light
  grey calculator with a green display (`data/icons/hicolor/scalable/apps/org.gnome.Calculator.svg` in
  [gnome-calculator](https://gitlab.gnome.org/GNOME/gnome-calculator)); KDE's KCalc takes Breeze's
  `accessories-calculator`, a dark calculator whose display reads 0 (`icons/apps/48/accessories-calculator.svg`
  in [breeze-icons](https://invent.kde.org/frameworks/breeze-icons)); elementary's Calculator four keys,
  plus, minus, times and equals (`apps/128/accessories-calculator.svg` in
  [icons](https://github.com/elementary/icons)).
- Calendars, for Calendar's icon (board 60): macOS 27 ships a white page under a red band, the
  month as black dots and today a red one, with no number (`AppIcon.icns` in
  `/System/Applications/Calendar.app`, looked at on macOS 27.2); GNOME's Calendar the same page under
  a purple band, today a purple disc (`data/icons/hicolor/scalable/apps/org.gnome.Calendar.svg` in
  [gnome-calendar](https://gitlab.gnome.org/GNOME/gnome-calendar)); Breeze's `office-calendar`, a link
  to `plan.svg`, a planner held by two rings with coloured event bars (`icons/apps/48/plan.svg` in
  [breeze-icons](https://invent.kde.org/frameworks/breeze-icons)); elementary's Calendar a page under a
  red band with two rings, today a red dot (`data/icons/128.svg` in
  [calendar](https://github.com/elementary/calendar)).
- Clocks, for Clock's icon (board 61): macOS 27 ships a white face with the twelve numerals on a
  black plate, black hands at ten past ten and an orange seconds hand (`AppIcon.icns` in
  `/System/Applications/Clock.app`, looked at on macOS 27.2); GNOME's Clocks a dark face in a white
  rim with a red seconds hand (`data/icons/hicolor/scalable/apps/org.gnome.clocks.svg` in
  [gnome-clocks](https://gitlab.gnome.org/GNOME/gnome-clocks)); KDE's Clock a blue face in a light rim
  with a red seconds hand (`org.kde.kclock.svg` in [kclock](https://invent.kde.org/utilities/kclock)).
- Settings apps, for Settings' icon (board 62): macOS 27 ships a white gear with many fine teeth
  and three spokes, a fainter gear behind it, on a grey plate (`Settings.icns` in
  `/System/Applications/System Settings.app`, looked at on macOS 27.2); GNOME's Settings a light grey
  gear on its own (`data/icons/hicolor/scalable/apps/org.gnome.Settings.svg` in
  [gnome-control-center](https://gitlab.gnome.org/GNOME/gnome-control-center)); KDE's System Settings
  two sliders on a dark panel (`icons/apps/48/systemsettings.svg` in
  [breeze-icons](https://invent.kde.org/frameworks/breeze-icons)); elementary's Settings silver gears
  on a dark plate (`data/icons/128.svg` in [settings](https://github.com/elementary/settings)).
- System monitors, for System Monitor's icon (board 63): macOS 27 ships a green line spiking like a
  heartbeat over a dark green grid on a black plate (`AppIcon.icns` in
  `/System/Applications/Utilities/Activity Monitor.app`, looked at on macOS 27.2); GNOME's System
  Monitor a screen in a white case with a yellow spike (`data/icons/public/hicolor/scalable/apps/org.gnome.SystemMonitor.svg`
  in [gnome-system-monitor](https://gitlab.gnome.org/GNOME/gnome-system-monitor)); Breeze's
  `utilities-system-monitor` a green area graph on a dark panel (`icons/apps/48/utilities-system-monitor.svg`
  in [breeze-icons](https://invent.kde.org/frameworks/breeze-icons)); elementary's a cyan heartbeat on a
  dark blue screen (`apps/128/utilities-system-monitor.svg` in [icons](https://github.com/elementary/icons)).
- Terminals, for Terminal's icon (board 64): macOS 27 ships a white prompt and cursor at the top
  left of a black plate (`Terminal.icns` in `/System/Applications/Utilities/Terminal.app`, looked at
  on macOS 27.2); GNOME's Console a blue prompt and cursor at the top left of a dark screen in a grey
  frame (`data/org.gnome.Console.svg` in [console](https://gitlab.gnome.org/GNOME/console)); Breeze's
  `utilities-terminal` one large white chevron on a dark panel (`icons/apps/48/utilities-terminal.svg`
  in [breeze-icons](https://invent.kde.org/frameworks/breeze-icons)).
- Software stores, for Software's icon (board 65): macOS 27 ships a white letter A built of a pencil,
  a brush and a ruler on a blue plate (`AppIcon.icns` in `/System/Applications/App Store.app`, looked
  at on macOS 27.2); GNOME Software a white shopping bag holding three coloured app shapes
  (`data/icons/hicolor/scalable/org.gnome.Software.svg` in
  [gnome-software](https://gitlab.gnome.org/GNOME/gnome-software)); Breeze's `plasmadiscover` a blue
  shopping bag with a white arrow (`icons/apps/48/muondiscover.svg`, which `plasmadiscover` links to, in
  [breeze-icons](https://invent.kde.org/frameworks/breeze-icons)); elementary's AppCenter a shop front
  with a purple awning (`data/icons/app/128.svg` in [appcenter](https://github.com/elementary/appcenter)).
- Text editors, for Text Editor's icon (board 66): macOS 27 ships ruled paper filling the plate, grey
  rules and a red margin line with nothing written (`AppIcon.icns` in
  `/System/Applications/TextEdit.app`, looked at on macOS 27.2); GNOME's Text Editor a page with a
  blue header and its corner turned, an orange pencil across it (`data/icons/org.gnome.TextEditor.svg`
  in [gnome-text-editor](https://gitlab.gnome.org/GNOME/gnome-text-editor)); Breeze's `kate` the
  app's woodpecker on a blue disc (`icons/apps/48/kate.svg` in
  [breeze-icons](https://invent.kde.org/frameworks/breeze-icons)); elementary's Code a cream page with
  braces over a dark page (`data/icons/128.svg` in [code](https://github.com/elementary/code)).
- Photo apps, for Images' icon (board 67): macOS 27 ships Photos as a flower of eight overlapping
  petals in the colours of a rainbow on a white plate (`AppIcon.icns` in `/System/Applications/Photos.app`,
  looked at on macOS 27.2), Apple's own artwork, so only its idea, colour filling the plate, is taken;
  GNOME's Image Viewer a picture of hills and a sun, blue to orange, on a stack of prints under a
  magnifier (`data/icons/hicolor/scalable/apps/org.gnome.Loupe.svg` in
  [loupe](https://gitlab.gnome.org/GNOME/loupe)); Breeze's `gwenview` a pink eye whose iris is a
  picture of hills and a sun, and its `digikam` a camera lens (`icons/apps/48/` in
  [breeze-icons](https://invent.kde.org/frameworks/breeze-icons)); elementary's Photos a stack of
  prints, the front one a picture of a purple dusk with a palm and a low sun (`data/icons/128.svg` in
  [photos](https://github.com/elementary/photos)).
- Screenshot tools, for Screenshot's icon (board 68): macOS 27 ships a black camera between the grey
  corners of a selection on a white plate (`AppIcon.icns` in
  `/System/Applications/Utilities/Screenshot.app`, looked at on macOS 27.3); GNOME has no app since its
  shell captures the screen (`js/ui/screenshot.js` in
  [gnome-shell](https://gitlab.gnome.org/GNOME/gnome-shell)), and its theme's symbol is a camera before a
  screen's frame (`Adwaita/symbolic/legacy/applets-screenshooter-symbolic.svg` in
  [adwaita-icon-theme](https://gitlab.gnome.org/GNOME/adwaita-icon-theme)); Breeze's `spectacle` a
  monitor with a white camera between a selection's corners (`icons/apps/48/ksnapshot.svg`, which
  `spectacle.svg` links to, in [breeze-icons](https://invent.kde.org/frameworks/breeze-icons));
  elementary's Screenshot a dashed selection on a dark plate with red scissors at its corner
  (`data/icons/128.svg` in [screenshot](https://github.com/elementary/screenshot)).
- Microsoft: [app icon design](https://learn.microsoft.com/windows/apps/design/iconography/app-icon-design)
  gives each icon its own silhouette, seen straight on, with subtle gradients in one or two steps
  hinting at light from the top left, and none in high contrast.

### Networking

Which daemon owns the links, how a settings window drives it, who handles Wi-Fi, DNS and time, and
where the configuration is kept. Here:
[Network and trust](https://github.com/eQuantic/equantic-os/wiki/NetworkAndTrust#the-network).

- Upstream: systemd-networkd, `.network` files matched to links in
  [`networkd-network.c`](https://github.com/systemd/systemd/blob/main/src/network/networkd-network.c)
  (`network_load`) and applied in
  [`networkd-link.c`](https://github.com/systemd/systemd/blob/main/src/network/networkd-link.c)
  (`link_reconfigure_full`); [`resolved.c`](https://github.com/systemd/systemd/blob/main/src/resolve/resolved.c)
  and [`timesyncd.c`](https://github.com/systemd/systemd/blob/main/src/timesync/timesyncd.c); docs:
  [systemd.network(5)](https://www.freedesktop.org/software/systemd/man/latest/systemd.network.html),
  [org.freedesktop.network1(5)](https://www.freedesktop.org/software/systemd/man/latest/org.freedesktop.network1.html),
  [systemd-resolved.service(8)](https://www.freedesktop.org/software/systemd/man/latest/systemd-resolved.service.html),
  [writing network configuration managers](https://github.com/systemd/systemd/blob/main/docs/WRITING_NETWORK_CONFIGURATION_MANAGERS.md),
  [network online](https://systemd.io/NETWORK_ONLINE/). NetworkManager, the API most settings windows
  drive: [`nm-manager.c`](https://gitlab.freedesktop.org/NetworkManager/NetworkManager/-/blob/main/src/core/nm-manager.c),
  DNS handed to resolved in
  [`nm-dns-systemd-resolved.c`](https://gitlab.freedesktop.org/NetworkManager/NetworkManager/-/blob/main/src/core/dns/nm-dns-systemd-resolved.c),
  Wi-Fi through iwd in [`nm-device-iwd.c`](https://gitlab.freedesktop.org/NetworkManager/NetworkManager/-/blob/main/src/core/devices/wifi/nm-device-iwd.c);
  docs: [NetworkManager.conf](https://networkmanager.dev/docs/api/latest/NetworkManager.conf.html),
  [keyfiles](https://networkmanager.dev/docs/api/latest/nm-settings-keyfile.html). iwd:
  [`station.c`](https://git.kernel.org/pub/scm/network/wireless/iwd.git/tree/src/station.c) and the
  D-Bus API a window uses, [`station-api.txt`](https://git.kernel.org/pub/scm/network/wireless/iwd.git/tree/doc/station-api.txt).
- Fedora: NetworkManager, with systemd-resolved by default since
  [Fedora 33](https://fedoraproject.org/wiki/Changes/systemd-resolved) and keyfiles instead of
  `ifcfg-rh` from [the same release](https://fedoraproject.org/wiki/Changes/NetworkManager_keyfile_instead_of_ifcfg_rh);
  networkd and resolved in packages of their own, in
  [`systemd.spec`](https://src.fedoraproject.org/rpms/systemd/blob/rawhide/f/systemd.spec). CoreOS:
  everything ends as NetworkManager keyfiles,
  [host network configuration](https://docs.fedoraproject.org/en-US/fedora-coreos/sysconfig-network-configuration/).
- Debian: `/etc/network/interfaces` and [ifupdown](https://salsa.debian.org/debian/ifupdown) on a
  server, NetworkManager on a desktop; the installer writes either, or netplan, in netcfg's
  [`write_interface.c`](https://salsa.debian.org/installer-team/netcfg/-/blob/master/write_interface.c),
  [`nm-conf.c`](https://salsa.debian.org/installer-team/netcfg/-/blob/master/nm-conf.c) and
  [`netplan-conf.c`](https://salsa.debian.org/installer-team/netcfg/-/blob/master/netplan-conf.c);
  docs: [NetworkConfiguration](https://wiki.debian.org/NetworkConfiguration).
- Ubuntu: netplan, one YAML written out for networkd or for NetworkManager, in
  [`networkd.c`](https://github.com/canonical/netplan/blob/main/src/networkd.c),
  [`nm.c`](https://github.com/canonical/netplan/blob/main/src/nm.c) and
  [`generate.c`](https://github.com/canonical/netplan/blob/main/src/generate.c) (`any_networkd`,
  `any_nm`: only the backend needed is started); docs:
  [the YAML](https://netplan.readthedocs.io/en/stable/netplan-yaml/). Ubuntu Core:
  [NetworkManager as a system snap](https://documentation.ubuntu.com/core/explanation/system-snaps/network-manager/).
- GNOME OS: NetworkManager on and networkd off, in
  [`80-network.preset`](https://gitlab.gnome.org/GNOME/gnome-build-meta/-/blob/master/files/systemd-presets/system-preset/80-network.preset).
- ChromeOS: a connection manager of its own,
  [shill](https://chromium.googlesource.com/chromiumos/platform2/+/HEAD/shill/README.md).
- Arch: archinstall copies the live image's iwd and networkd configuration and turns networkd and
  resolved on, in [`installer.py`](https://github.com/archlinux/archinstall/blob/master/archinstall/lib/installer.py)
  (`copy_iso_network_config`). NixOS: NetworkManager's Wi-Fi backend a choice, in
  [`networkmanager.nix`](https://github.com/NixOS/nixpkgs/blob/master/nixos/modules/services/networking/networkmanager.nix).
