{ pkgs ? import <nixpkgs> {} }:
pkgs.mkShell {
  nativeBuildInputs = with pkgs; [ 
  	rustc 
	cargo 
	gcc 
	hdf5
        neovim
        fish
  ];

  shellHook = ''
    alias vim='nvim'
  '';

  RUST_SRC_PATH = "${pkgs.rust.packages.stable.rustPlatform.rustLibSrc}";
}

