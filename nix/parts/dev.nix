{
  perSystem =
    {
      pkgs,
      config,
      rustToolchain,
      ...
    }:
    {
      devShells.default = pkgs.mkShell {
        name = "app-dev";
        packages = [
          rustToolchain
          pkgs.cargo-nextest
          pkgs.cargo-generate
          pkgs.watchexec
        ];

        shellHook = ''
          ${config.pre-commit.installationScript}
          echo "🦀 Rust $(rustc --version) dev environment loaded!"
        '';
      };
    };
}
