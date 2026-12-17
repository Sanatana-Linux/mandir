self: {
  config,
  lib,
  pkgs,
  ...
}: let
  cfg = config.programs.mandir;
in {
  options.programs.mandir = {
    enable = lib.mkEnableOption "mandir, a Rust/Smithay Wayland compositor with the mshell desktop shell";

    package = lib.mkOption {
      type = lib.types.package;
      default = self.packages.${pkgs.stdenv.hostPlatform.system}.mandir;
      defaultText = lib.literalExpression "mandir.packages.\${pkgs.stdenv.hostPlatform.system}.mandir";
      description = "The mandir package to use.";
    };

    shell.enable = lib.mkOption {
      type = lib.types.bool;
      default = true;
      description = ''
        Start mshell (bar, menus, notifications, lock screen) with every
        mandir session. The unit only runs in a mandir session.
      '';
    };

    mpower.enable = lib.mkOption {
      type = lib.types.bool;
      default = config.services.power-profiles-daemon.enable;
      defaultText = lib.literalExpression "config.services.power-profiles-daemon.enable";
      description = ''
        Start mpower (automatic power profiles from CPU load and AC state)
        with every mandir session. It drives power-profiles-daemon.
      '';
    };

    greeter = {
      enable = lib.mkEnableOption "mlogind as the display manager (the GTK4/TTY greeter on a bare VT; replaces greetd/lightdm/sddm — do not enable two display managers)";
      autologinUser = lib.mkOption {
        type = lib.types.nullOr lib.types.str;
        default = null;
        description = ''
          User logged in automatically once per boot, before any greeter
          appears (both this and `greeter.autologinSession` must be set).
          On logout the normal greeter takes over.
        '';
      };
      autologinSession = lib.mkOption {
        type = lib.types.str;
        default = "mandir-uwsm";
        description = "Session mlogind autologins into (a name from `mlogind envs`).";
      };
    };
  };

  config = lib.mkIf cfg.enable {
    environment.systemPackages = [cfg.package];
    # Wallpapers and starter profiles (share/mandir) and the shell's data
    # (share/mshell) are looked up through XDG_DATA_DIRS.
    # With the mlogind greeter on, also link the session directories it
    # scans for its session list (DM modules that generate their own
    # lists don't need this, a scanning greeter does).
    environment.pathsToLink =
      ["/share/mandir" "/share/mshell"]
      ++ lib.optionals cfg.greeter.enable [
        "/share/xsessions"
        "/share/wayland-sessions"
      ];

    # The login entry is the uwsm-managed session (share/wayland-sessions/
    # mandir-uwsm.desktop); uwsm activates graphical-session.target, which
    # starts mshell. uwsm's own units come from its module.
    services.displayManager.sessionPackages = [cfg.package];
    programs.uwsm.enable = lib.mkDefault true;

    # mshell.service, mpower.service and mandir-portal.service ship in the
    # package; NixOS ignores their [Install] sections, so the wants are
    # declared here.
    systemd.packages = [cfg.package];
    # Declared on the target, NOT as systemd.user.services.<name>.wantedBy:
    # any services.<name> attribute makes NixOS emit an overrides.conf that
    # pins PATH to coreutils/systemd, which hides every user app from the
    # launcher (GLib drops .desktop entries whose Exec isn't on PATH).
    systemd.user.targets.graphical-session.wants =
      lib.optional cfg.shell.enable "mshell.service"
      ++ lib.optional cfg.mpower.enable "mpower.service";

    # mandir-portal serves ScreenCast / Screenshot / GlobalShortcuts; the gtk
    # backend serves the rest. The routing is the package's
    # mandir-portals.conf (XDG_CURRENT_DESKTOP=mandir).
    services.dbus.packages = [cfg.package];
    xdg.portal = {
      enable = lib.mkDefault true;
      extraPortals = [cfg.package pkgs.xdg-desktop-portal-gtk];
      configPackages = [cfg.package];
    };

    # mlogind greeter (opt-in): the package ships the unit + /etc assets;
    # the module links them in, points the session/PATH config at the
    # NixOS system profile, and creates the greeter user. The GUI greeter
    # falls back to the in-process TTY greeter if mandir/mgreet cannot
    # start, so a broken graphical stack cannot lock the machine out.
    systemd.services.mlogind = lib.mkIf cfg.greeter.enable {
      wantedBy = ["graphical.target"];
      # mlogind owns /dev/tty2 (its unit's TTYPath); a console getty there
      # would fight it for the keyboard.
      conflicts = ["getty@tty2.service"];
      after = ["getty@tty2.service"];
      # Declaring systemd.services.mlogind makes NixOS emit an
      # overrides.conf that pins PATH to coreutils/findutils/systemd. The
      # greeter ladder resolves `mandir`, `mgreet` and `mctl` through
      # PATH (`crate::which`), so without this they vanish and mlogind
      # silently falls back to the TTY greeter. The optional cage host's
      # `cage`/`foot` live in the system profile, if installed.
      path = [cfg.package config.system.path];
    };

    users = lib.mkIf cfg.greeter.enable {
      users.mlogind-greeter = {
        isSystemUser = true;
        group = "mlogind-greeter";
        description = "mlogind greeter";
        home = "/nonexistent";
        createHome = false;
        shell = "/bin/false";
      };
      groups.mlogind-greeter = {};
    };

    environment.etc = lib.mkIf cfg.greeter.enable {
      "mlogind/config.toml".source = pkgs.writeText "mlogind-config.toml" (
        let
          upstream = builtins.readFile ../mlogind/extra/config.toml;
          nixosPaths = builtins.replaceStrings [
            "/usr/local/sbin:/usr/local/bin:/usr/bin:/bin"
            "/usr/bin/xauth"
            "/usr/bin/X"
            "/usr/share/xsessions"
            "/usr/share/wayland-sessions"
          ] [
            "/run/current-system/sw/bin"
            "/run/current-system/sw/bin/xauth"
            "/run/current-system/sw/bin/X"
            "/run/current-system/sw/share/xsessions"
            "/run/current-system/sw/share/wayland-sessions"
          ] upstream;
        in
          if cfg.greeter.autologinUser != null
          then
            builtins.replaceStrings [
              "user = \"\""
              "session = \"\""
            ] [
              "user = \"${cfg.greeter.autologinUser}\""
              "session = \"${cfg.greeter.autologinSession}\""
            ] nixosPaths
          else nixosPaths
      );
      "mlogind/variables.toml".source = "${cfg.package}/share/mlogind/variables.toml";
      "mlogind/xsetup.sh" = {
        source = "${cfg.package}/share/mlogind/xsetup.sh";
        mode = "0755";
      };
      "pam.d/mlogind".source = "${cfg.package}/share/mlogind/pam.d/mlogind";
      # The greeter opens its own logind session for XDG_RUNTIME_DIR and DRM.
      # NixOS's PAM has no shared module directory that includes systemd's
      # pam_systemd.so, so the upstream raw file's optional line silently fails
      # to load and mandir aborts with "XDG_RUNTIME_DIR is not set". Rewrite the
      # same stack with absolute module paths.
      "pam.d/mlogind-greeter".source = pkgs.writeText "mlogind-greeter.pam" ''
        #%PAM-1.0
        auth        required    ${config.security.pam.package}/lib/security/pam_env.so
        auth        required    ${config.security.pam.package}/lib/security/pam_permit.so
        account     required    ${config.security.pam.package}/lib/security/pam_permit.so
        password    required    ${config.security.pam.package}/lib/security/pam_deny.so
        session     optional    ${config.security.pam.package}/lib/security/pam_keyinit.so force revoke
        session     required    ${config.security.pam.package}/lib/security/pam_limits.so
        session     required    ${config.security.pam.package}/lib/security/pam_loginuid.so
        -session    optional    ${config.systemd.package}/lib/security/pam_systemd.so
      '';
      "pam.d/mlogind-autologin".source = "${cfg.package}/share/mlogind/pam.d/mlogind-autologin";
      "polkit-1/rules.d/60-mlogind-greeter.rules".source = "${cfg.package}/share/polkit-1/rules.d/60-mlogind-greeter.rules";
    };

    # The lockers (mlock, mshell's lock screen) authenticate against the
    # `mlock` PAM service.
    security.pam.services.mlock = {};
    security.polkit.enable = lib.mkDefault true;
    programs.xwayland.enable = lib.mkDefault true;
    services.graphical-desktop.enable = lib.mkDefault true;
  };
}
