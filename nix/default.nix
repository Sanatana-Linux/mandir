{
  lib,
  rustPlatform,
  # ── native (build-time tools) ──────────────────────────────────────────────
  pkg-config,
  wrapGAppsHook4, # GTK4 apps: GSettings schemas, pixbuf loaders, icon themes
  wayland-scanner,
  glib,
  # ── libraries (linked) ─────────────────────────────────────────────────────
  wayland,
  libxkbcommon,
  libinput,
  seatd, # libseat.so
  mesa, # DRM/KMS driver
  libgbm, # split out of mesa (≥ nixpkgs 24.11)
  libGL,
  pixman,
  libdrm,
  systemd, # libudev (smithay udev backend) + libsystemd
  libgudev,
  pcre2, # regex crate PCRE backend → window-rule regexes
  pam, # mlock / mlogind PAM auth
  aws-lc, # system AWS-LC for aws-lc-sys (newer nixpkgs rust builder forces system mode)
  sqlite, # -lsqlite3 (newer nixpkgs no longer propagates it transitively)
  cairo, # mlock software renderer
  pango, # text shaping (mlock + mshell)
  dbus,
  libnotify,
  gtk4,
  gtk4-layer-shell,
  gdk-pixbuf,
  graphene,
  fontconfig,
  freetype,
  gst_all_1, # media widget (album art, sound previews)
  alsa-lib,
  libpulseaudio,
  pipewire,
  mpv-unwrapped, # mshellctl links libmpv (wallpaper engine)
  xwayland,
  # ── runtime PATH tools (spawned by the compositor / shell) ──────────────────
  uwsm,
  xdg-desktop-portal,
  xdg-desktop-portal-gtk,
  grim,
  slurp,
  wl-clipboard,
  swappy,
  wf-recorder,
  tesseract,
  zbar,
  ffmpeg,
  v4l-utils,
  pulseaudio,
  xdg-utils,
  coreutils,
  enableXWayland ? true,
}: let
  # One source of truth for the version: the workspace manifest.
  version = (lib.importTOML ../Cargo.toml).workspace.package.version;
  tesseractForScreenshot = tesseract.override {enableLanguages = ["eng" "tur"];};
in
  rustPlatform.buildRustPackage {
    pname = "mandir";
    inherit version;

    src = lib.fileset.toSource {
      root = ../.;
      # The cargo workspace plus the data files the install phase ships;
      # CI config, docs and the Nix files themselves stay out of the source
      # hash, so editing them doesn't rebuild the package.
      fileset = lib.fileset.difference ../. (lib.fileset.unions [
        (lib.fileset.maybeMissing ../.github)
        (lib.fileset.maybeMissing ../wiki)
        (lib.fileset.maybeMissing ../target)
        (lib.fileset.maybeMissing ../result)
        ../nix
        ../flake.nix
        ../flake.lock
      ]);
    };

    cargoLock = {
      lockFile = ../Cargo.lock;
      # smithay is a git dependency. Fetching it with builtins.fetchGit at
      # the rev Cargo.lock pins needs no hand-maintained output hash, so a
      # smithay bump can't leave the flake with a stale one.
      allowBuiltinFetchGit = true;
    };

    nativeBuildInputs = [
      pkg-config
      rustPlatform.bindgenHook # libclang for bindgen (pam, libspa, …)
      wrapGAppsHook4
      wayland-scanner
      glib
    ];

    buildInputs =
      [
        # compositor / smithay
        wayland
        libxkbcommon
        libinput
        seatd
        mesa
        libgbm
        libGL
        pixman
        libdrm
        systemd
        libgudev
        pcre2
        # auth + text + ipc (mlock, mlogind, mshell)
        pam
        aws-lc
        sqlite
        cairo
        pango
        glib
        dbus
        libnotify
        # mshell (gtk4 + relm4)
        gtk4
        gtk4-layer-shell
        gdk-pixbuf
        graphene
        fontconfig
        freetype
        # media: gstreamer + audio
        gst_all_1.gstreamer
        gst_all_1.gst-plugins-base
        gst_all_1.gst-plugins-good
        gst_all_1.gst-plugins-bad
        alsa-lib
        libpulseaudio
        pipewire
        # mshellctl → libmpv
        mpv-unwrapped
      ]
      ++ lib.optionals enableXWayland [xwayland];

    # Two cargo invocations, exactly install.sh's build groups — do NOT
    # merge them into one (which is what buildRustPackage's default build
    # does on a virtual workspace). Cargo unifies features per invocation:
    # building the shell crates together with the compositor turns on
    # zbus's `tokio` feature for the zbus mandir links, and mandir — which
    # drives zbus on async-io and never starts a Tokio runtime — panics at
    # startup ("there is no reactor running"). scripts/build-groups.sh says
    # which crate belongs where and why.
    buildPhase = ''
      runHook preBuild
      export MANDIR_DATA_DIR="$out/share"
      export MANDIR_ENV_PROGRAM="${coreutils}/bin/env"
      cargo build --frozen --release -j "$NIX_BUILD_CORES" \
        -p mandir -p start-mandir \
        -p mctl -p mlock -p mrandr -p mscreenshot -p mlogind -p mpower \
        -p mcal
      # mshell runs its root helper by absolute path, and the polkit policy
      # names the same one: point both at the store, not /usr/lib/mshell.
      export MSHELL_PRIVILEGED_HELPER="$out/lib/mshell/mshell-privileged"
      cargo build --frozen --release -j "$NIX_BUILD_CORES" \
        -p mshell -p mshellctl -p mshellshare -p mpicker \
        -p mkeys -p mgreet \
        -p mandir-portal -p mshell-privileged
      runHook postBuild
    '';

    # The workspace tests want a live Wayland/D-Bus/GPU seat; CI runs them.
    doCheck = false;

    # Mirrors install.sh's layout: binaries, the uwsm session entry +
    # its wrapper scripts, the user units, the mandir-portal backend, data
    # files and man pages — with every /usr path rewritten to $out.
    installPhase = ''
      runHook preInstall
      rel=target/release
      for bin in \
          mandir start-mandir \
          mctl mlock mrandr mscreenshot mlogind mgreet mpower \
          mshell mshellctl mshellshare mpicker mkeys mcal; do
        install -Dm755 "$rel/$bin" "$out/bin/$bin"
      done
      install -Dm755 "$rel/mandir-portal" "$out/lib/mandir/mandir-portal"
      install -Dm755 "$rel/mshell-privileged" "$out/lib/mshell/mshell-privileged"

      # usr <file>: point the /usr (and /usr/local) paths at this package.
      usr() {
        substituteInPlace "$1" \
          --replace-quiet /usr/local/bin/ "$out/bin/" \
          --replace-quiet /usr/bin/ "$out/bin/" \
          --replace-quiet /usr/lib/mandir/ "$out/lib/mandir/" \
          --replace-quiet /usr/lib/mshell/ "$out/lib/mshell/"
      }

      # mshell's root helper's polkit actions (NixOS links share/polkit-1
      # of systemPackages); exec.path must be the store path pkexec runs.
      install -Dm644 mshell-crates/mshell-privileged/data/org.mandir.mshell.privileged.policy \
        "$out/share/polkit-1/actions/org.mandir.mshell.privileged.policy"
      usr "$out/share/polkit-1/actions/org.mandir.mshell.privileged.policy"

      # Session: the uwsm-managed entry only (install.sh's layout says
      # why the bare `Exec=mandir` entry is not offered).
      install -Dm755 contrib/sessions/mandir-uwsm-session "$out/bin/mandir-uwsm-session"
      install -Dm755 contrib/sessions/mandir-session "$out/bin/mandir-session"
      install -Dm644 contrib/sessions/mandir-uwsm.desktop \
        "$out/share/wayland-sessions/mandir-uwsm.desktop"
      usr "$out/share/wayland-sessions/mandir-uwsm.desktop"
      install -Dm644 contrib/sessions/uwsm-env-mandir "$out/etc/xdg/uwsm/env-mandir"

      # mlogind login manager: system unit + /etc assets for the NixOS
      # module (programs.mandir.greeter) to link into place.
      install -Dm644 mlogind/extra/mlogind.service "$out/lib/systemd/system/mlogind.service"
      usr "$out/lib/systemd/system/mlogind.service"
      install -Dm644 mlogind/extra/config.toml "$out/share/mlogind/config.toml"
      install -Dm755 mlogind/extra/xsetup.sh "$out/share/mlogind/xsetup.sh"
      install -Dm644 mlogind/extra/mlogind.pam "$out/share/mlogind/pam.d/mlogind"
      install -Dm644 mlogind/extra/mlogind-greeter.pam "$out/share/mlogind/pam.d/mlogind-greeter"
      install -Dm644 mlogind/extra/mlogind-autologin.pam "$out/share/mlogind/pam.d/mlogind-autologin"
      install -Dm644 mlogind/extra/mlogind.sysusers "$out/lib/sysusers.d/mlogind.conf"
      install -Dm644 mlogind/extra/60-mlogind-greeter.rules \
        "$out/share/polkit-1/rules.d/60-mlogind-greeter.rules"

      # User units (NixOS: systemd.packages; the module adds the wants).
      install -Dm644 assets/mshell.service "$out/lib/systemd/user/mshell.service"
      install -Dm644 mpower/mpower.service "$out/lib/systemd/user/mpower.service"
      install -Dm644 assets/mandir-portal.service "$out/lib/systemd/user/mandir-portal.service"
      for unit in "$out"/lib/systemd/user/*.service; do usr "$unit"; done

      # Portal backend: registration, D-Bus activation, preferences.
      install -Dm644 assets/mandir.portal "$out/share/xdg-desktop-portal/portals/mandir.portal"
      install -Dm644 assets/mandir-portals.conf "$out/share/xdg-desktop-portal/mandir-portals.conf"
      install -Dm644 assets/dbus/org.freedesktop.impl.portal.desktop.mandir.service \
        "$out/share/dbus-1/services/org.freedesktop.impl.portal.desktop.mandir.service"
      usr "$out/share/dbus-1/services/org.freedesktop.impl.portal.desktop.mandir.service"

      # Icons, the MandirMaterial icon theme, wallpapers, shell data.
      mkdir -p "$out/share/icons/MandirMaterial" "$out/share/mshell/scss" "$out/share/fonts/truetype/mandir"
      cp -a assets/icons/MandirMaterial/. "$out/share/icons/MandirMaterial/"
      install -Dm644 -t "$out/share/mandir/wallpapers" assets/wallpapers/default.jpg assets/wallpapers/mandir-hero.png
      install -Dm644 -t "$out/share/mandir/mshell/profiles" mshell/examples/profiles/*.yaml
      install -Dm644 -t "$out/share/mshell/sounds" mshell-crates/mshell-sounds/assets/*.ogg
      cp -a mstyle/scss/. "$out/share/mshell/scss/"
      install -Dm644 assets/fonts/Dimitri.ttf "$out/share/fonts/truetype/mandir/Dimitri.ttf"
      install -Dm644 assets/fonts/DimitriNerdFontPropo-Regular.ttf \
        "$out/share/fonts/truetype/mandir/DimitriNerdFontPropo-Regular.ttf"

      # Man pages, completions, examples, licenses.
      install -Dm644 -t "$out/share/man/man1" man/*.1
      for tool in mctl mshellctl; do
        install -Dm644 "contrib/completions/$tool.bash" "$out/share/bash-completion/completions/$tool"
        install -Dm644 "contrib/completions/_$tool" "$out/share/zsh/site-functions/_$tool"
        install -Dm644 "contrib/completions/$tool.fish" "$out/share/fish/vendor_completions.d/$tool.fish"
      done
      install -Dm644 mandir/src/config.example.conf "$out/share/doc/mandir/config.example.conf"
      install -Dm644 -t "$out/share/doc/mandir/layouts" mrandr/examples/layout_*.conf
      install -Dm644 -t "$out/share/licenses/mandir" LICENSE licenses/*
      for lic in mlogind/LICENSE-MIT mlogind/LICENSE-APACHE; do
        install -Dm644 "$lic" "$out/share/licenses/mandir/mlogind-$(basename "$lic")"
      done
      runHook postInstall
    '';

    # Tools the compositor/shell spawn at runtime go on PATH; wrapGAppsHook4
    # threads gappsWrapperArgs into every wrapped binary.
    preFixup = ''
      gappsWrapperArgs+=(
        --prefix XDG_DATA_DIRS : "$out/share:/run/current-system/sw/share"
        --prefix PATH : ${lib.makeBinPath ([
          uwsm
          xdg-desktop-portal
          xdg-desktop-portal-gtk
          grim
          slurp
          wl-clipboard
          swappy
          wf-recorder
          tesseractForScreenshot
          zbar
          ffmpeg
          v4l-utils
          pulseaudio
          xdg-utils
          libnotify
          coreutils
          fontconfig # compositor text rendering resolves the configured font with fc-match
          gtk4 # gtk4-launch: how mshell starts desktop apps
        ]
        ++ lib.optionals enableXWayland [xwayland])}
      )
    '';

    # smithay/wayland-sys, xkbcommon, EGL/GBM, libinput, libseat and udev are
    # dlopen()ed at runtime, so they never land in DT_NEEDED and the linker
    # drops them from the rpath; without this the compositor dies at start
    # with "could not load libwayland-server.so". Patch every ELF, including
    # the real binaries wrapGAppsHook4 moved to .<name>-wrapped.
    postFixup = ''
      runtimeRpath=${lib.makeLibraryPath [
        wayland
        libxkbcommon
        libinput
        seatd
        libgbm
        mesa
        libGL
        libdrm
        pixman
        systemd
      ]}
      for f in "$out"/bin/* "$out"/bin/.*-wrapped "$out"/lib/mandir/* "$out"/lib/mshell/*; do
        [ -f "$f" ] && isELF "$f" || continue
        patchelf --add-rpath "$runtimeRpath" "$f"
      done
    '';

    passthru = {
      # The wayland-sessions entry, for services.displayManager.sessionPackages.
      providedSessions = ["mandir-uwsm"];
    };

    meta = {
      mainProgram = "mandir";
      description = "Rust/Smithay Wayland tiling compositor with a first-party GTK4 desktop shell (mshell)";
      homepage = "https://github.com/Sanatana-Linux/mandir";
      license = lib.licenses.gpl3Plus;
      maintainers = [];
      platforms = lib.platforms.linux;
    };
  }
