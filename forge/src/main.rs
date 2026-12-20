//! forge: the eQuanticOS build tool.
//!
//! Recipes (recipes/<name>/recipe.toml) are built from source into packages;
//! images (images/<name>/image.toml) combine packages into something bootable.

mod boot;
mod build;
mod display;
mod evidence;
mod image;
mod keys;
mod recipe;
mod util;

use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "forge", about = "Builds eQuanticOS from source")]
struct Cli {
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// List the recipes and whether each one is built.
    List,
    /// Build recipes and their dependencies.
    Build { recipes: Vec<String> },
    /// Build an image: kernel plus initramfs, or a bootable disk.
    Image { image: String },
    /// Build an image and boot it with the console on this terminal.
    Run {
        image: String,
        /// Give it a screen, a keyboard and a tablet too, shown over VNC.
        #[arg(long)]
        display: bool,
    },
    /// Build an image, boot it headless and require its pass marker, then
    /// run its scenarios (disk images).
    Test {
        image: String,
        /// Run only this one: "boot" for the single-boot test, or a scenario.
        #[arg(long)]
        only: Option<String>,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let root = std::env::var_os("FORGE_ROOT")
        .map(PathBuf::from)
        .map_or_else(std::env::current_dir, Ok)
        .context("no working directory")?;
    if !root.join("recipes").is_dir() {
        bail!("{} has no recipes/ folder; run forge from the repository root", root.display());
    }
    let repo = recipe::Repo::load(&root)?;
    let layout = build::Layout::new(root.clone())?;

    match cli.command {
        Cmd::List => {
            for r in repo.all() {
                let state = if layout.package(&repo, r.name()).exists() { "built" } else { "-" };
                println!("{:<16} {:<10} {state}", r.name(), r.file.version);
            }
        }
        Cmd::Build { recipes } => {
            if recipes.is_empty() {
                bail!("name at least one recipe");
            }
            build::build(&repo, &layout, &recipes)?;
        }
        Cmd::Image { image } => {
            image::Image::load(&root, &image)?.assemble(&repo, &layout)?;
        }
        Cmd::Run { image, display } => {
            let img = image::Image::load(&root, &image)?;
            let assembled = img.assemble(&repo, &layout)?;
            boot::run(&assembled, display)?;
        }
        Cmd::Test { image, only } => {
            let img = image::Image::load(&root, &image)?;
            let wanted = |name: &str| only.as_deref().is_none_or(|o| o == name);
            if let Some(o) = &only {
                if o != "boot" && !img.file.scenario.iter().any(|s| &s.name == o) {
                    bail!("image {image} has no test named '{o}'");
                }
            }
            let assembled = img.assemble(&repo, &layout)?;
            if wanted("boot") {
                let spec = img
                    .file
                    .test
                    .as_ref()
                    .with_context(|| format!("image {image} has no [test] section"))?;
                boot::test(&assembled, spec)?;
            }
            for scenario in img.file.scenario.iter().filter(|s| wanted(&s.name)) {
                let updates = img.updates(&repo, &layout, scenario)?;
                let tls = keys::Keys::new(&layout)?.tls()?;
                boot::scenario(&assembled, scenario, &updates, &tls)?;
            }
        }
    }
    Ok(())
}
