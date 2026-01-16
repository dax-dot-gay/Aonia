{
    pkgs,
    inputs,
    ...
}:

{
    packages = [
        pkgs.git
        pkgs.nixgl.auto.nixGLDefault
        pkgs.webkitgtk_4_1
        pkgs.cargo-autoinherit
        pkgs.openssl
    ];

    overlays = [
        inputs.nixgl.overlays.default
    ];

    languages = {
        rust.enable = true;
        javascript = {
            enable = true;
            pnpm.enable = true;
        };
        typescript.enable = true;
    };

    scripts.dev.exec = ''
        cd $(git rev-parse --show-toplevel)
        cd aonia
        nixGL pnpm tauri dev
    '';
}
