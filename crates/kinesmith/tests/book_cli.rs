//! The book's CLI page names every subcommand and every long option the CLI has, so a new flag can't go undocumented.

use std::{fs, path::Path};

use clap::CommandFactory;

/// The CLI definition itself, compiled into this test; only its shape is read.
#[allow(dead_code)]
#[path = "../src/cli.rs"]
mod cli;

fn cli_page() -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../book/src/reference/cli.md")).unwrap()
}

/// `kinesmith <subcommand>` for each subcommand, and `--<long>` for each of its long options.
fn names_to_document() -> Vec<String> {
    let cli = cli::Cli::command();
    cli.get_subcommands()
        .flat_map(|subcommand| {
            let longs = subcommand
                .get_arguments()
                .filter_map(|arg| arg.get_long())
                .map(|long| format!("--{long}"));
            [format!("kinesmith {}", subcommand.get_name())]
                .into_iter()
                .chain(longs)
                .collect::<Vec<_>>()
        })
        .collect()
}

#[test]
fn the_cli_page_names_every_subcommand_and_long_option() {
    let page = cli_page();
    let missing: Vec<String> = names_to_document()
        .into_iter()
        .filter(|name| !page.contains(name.as_str()))
        .collect();
    assert!(missing.is_empty(), "not named on book/src/reference/cli.md: {missing:?}");
}

#[test]
fn the_walk_finds_the_render_range_options() {
    let names = names_to_document();
    assert!(
        names.contains(&"kinesmith render".to_string()) && names.contains(&"--from".to_string()),
        "{names:?}"
    );
}
