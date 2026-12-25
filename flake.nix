{
  description = "A small talk between two people, with nobody in the middle who can read it";

  inputs = {
    # One revision of Prosopon: the one that Cargo.toml names.
    prosopon.url = "github:fulfilium/prosopon/fd409961b802eb21fd0193a1e2345f226b0ac649";
    nixpkgs.follows = "prosopon/nixpkgs";
    flake-utils.follows = "prosopon/flake-utils";
  };

  outputs = { self, prosopon, nixpkgs, flake-utils }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        pkgs = import nixpkgs { inherit system; };
        inherit (nixpkgs) lib;
        framework = prosopon.lib.${system};
        wasm = framework.wasmOf {
          crate = "lalia";
          module = "lalia";
          src = lib.fileset.toSource { root = ./.; fileset = lib.fileset.unions [ ./Cargo.toml ./Cargo.lock ./crates ]; };
        };
        page = framework.pageOf { name = "lalia"; src = ./web/page; inherit wasm; assets = framework.looks.warm; };
      in
      {
        packages = { default = page; inherit wasm; };

        # Serves the page (127.0.0.1:8788, or the port that an argument names) and the relay that the page names, both on
        # this machine alone. When one of them ends, both do.
        apps.default = {
          type = "app";
          program = toString (pkgs.writeShellScript "lalia" ''
            trap 'kill $(jobs -p)' EXIT
            ${pkgs.nodejs_24}/bin/node ${./relay/relay.mjs} > /dev/null &
            ${(framework.appOf page).program} "$@" &
            wait -n
          '');
          meta.description = "Serve the talk and its relay on this machine";
        };

        # `nix run .#check` runs what CI runs, part by part, or the parts that are named.
        apps.check = framework.check;

        devShells.default = pkgs.mkShell {
          packages = with pkgs; [ cargo rustc rustfmt clippy esbuild typescript nodejs_24 chromium zbar ];
          # The browser scene's harness, of the same revision as the page.
          PROSOPON = prosopon;
          PROSOPON_CHROMIUM = "chromium";
          # A runner has no fonts, and the browser needs one.
          FONTCONFIG_FILE = pkgs.makeFontsConf { fontDirectories = [ pkgs.dejavu_fonts.minimal ]; };
        };
      });
}
