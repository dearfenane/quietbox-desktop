package:
{ lib, pkgs, config, ... }:
let
  cfg = config.services.quietbox;
  format = pkgs.formats.toml { };
  configFile =
    if cfg.user != null
    then "${config.users.users.${cfg.user}.home}/.config/quietbox/config.toml"
    else format.generate "quietbox.toml" ({ enabled = true; } // cfg.settings);
in
{
  options.services.quietbox = {
    enable = lib.mkEnableOption "the quietbox DPI bypass";
    user = lib.mkOption {
      type = lib.types.nullOr lib.types.str;
      default = null;
      description = "The user who runs the app. The service follows what this user sets there.";
    };
    settings = lib.mkOption {
      type = format.type;
      default = { };
      description = "The contents of config.toml, for using the service without the app.";
    };
  };

  config = lib.mkIf cfg.enable {
    assertions = [{
      assertion = cfg.user == null || cfg.settings == { };
      message = "services.quietbox: set either user or settings";
    }];
    environment.systemPackages = [ package ];
    security.polkit.enable = true;
    systemd.services.quietbox = {
      description = "quietbox DPI bypass";
      after = [ "network.target" ];
      wantedBy = [ "multi-user.target" ];
      serviceConfig = {
        ExecStart = "${package}/bin/quietboxd run --config ${configFile}";
        Restart = "on-failure";
        RestartSec = 2;
        CapabilityBoundingSet = "CAP_NET_ADMIN CAP_NET_RAW CAP_DAC_READ_SEARCH";
        RestrictAddressFamilies = "AF_NETLINK AF_UNIX AF_INET AF_INET6";
        NoNewPrivileges = true;
        DevicePolicy = "closed";
        KeyringMode = "private";
        PrivateTmp = true;
        PrivateMounts = true;
        ProtectHome = if cfg.user != null then "read-only" else true;
        ProtectHostname = true;
        ProtectKernelModules = true;
        ProtectKernelTunables = true;
        ProtectSystem = "strict";
        ReadWritePaths = "/run"; # the app reads the state of the service there
        ProtectProc = "invisible";
        RemoveIPC = true;
      };
    };
  };
}
