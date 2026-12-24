//! Builds the site into `dist/`, which can be served by any web server: `cargo xtask build`

use std::{
    env,
    error::Error,
    fs, io,
    path::{Path, PathBuf},
    process::Command,
};

use base64::prelude::{BASE64_STANDARD, Engine};
use sha2::{Digest, Sha256};
use wasm_bindgen_cli_support::Bindgen;

/// The folder with everything that is loaded by the page. It gets the version in its name, so that
/// files of different versions are never mixed, whatever is still in a cache.
const APP: &str = "app";

/// Files that are not needed when the app is used offline
const ONLINE_ONLY: [&str; 2] = ["service-worker.js", "screenshot-1.png"];

fn main() -> Result<(), Box<dyn Error>> {
    match env::args().nth(1).as_deref() {
        Some("build") => build(),
        _ => Err("usage: cargo xtask build".into()),
    }
}

fn build() -> Result<(), Box<dyn Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .ok_or("xtask is not in the workspace")?;
    let target = root.join("target");
    let status = Command::new(env::var_os("CARGO").unwrap_or("cargo".into()))
        .current_dir(root)
        .args(["build", "--release", "--lib", "--package", "mark2"])
        .args(["--target", "wasm32-unknown-unknown", "--target-dir"])
        .arg(&target)
        .status()?;
    if !status.success() {
        return Err("the app could not be compiled".into());
    }

    let dist = root.join("dist");
    if dist.exists() {
        fs::remove_dir_all(&dist)?;
    }
    copy_folder(&root.join("web"), &dist)?;
    Bindgen::new()
        .input_path(target.join("wasm32-unknown-unknown/release/mark2.wasm"))
        .web(true)?
        .typescript(false)
        .remove_name_section(true)
        .remove_producers_section(true)
        .generate(dist.join(APP))?;

    let version = version(&dist)?;
    let app = format!("{APP}-{version}");
    fs::rename(dist.join(APP), dist.join(&app))?;
    fill_in(
        &dist.join("index.html"),
        &format!("\"{APP}/"),
        &format!("\"{app}/"),
    )?;
    let worker = dist.join("service-worker.js");
    fill_in(&worker, "VERSION", &version)?;
    fill_in(&worker, "[/* ASSETS */]", &assets(&dist)?)?;

    println!("Built version {version} in {}", dist.display());
    Ok(())
}

fn copy_folder(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_folder(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

/// Returns the paths of all the files in a folder in a fixed order.
fn files(folder: &Path) -> io::Result<Vec<PathBuf>> {
    let mut paths = Vec::new();
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            paths.extend(files(&entry.path())?);
        } else {
            paths.push(entry.path());
        }
    }
    paths.sort();
    Ok(paths)
}

/// The version changes whenever any of the files does.
fn version(dist: &Path) -> io::Result<String> {
    let mut hash = Sha256::new();
    for path in files(dist)? {
        hash.update(url(dist, &path));
        hash.update(Sha256::digest(fs::read(path)?));
    }
    let hash = hash.finalize();
    Ok(hash[..6].iter().map(|byte| format!("{byte:02x}")).collect())
}

/// Returns the list of the files that the service worker keeps, with their hashes for the
/// Subresource Integrity.
fn assets(dist: &Path) -> io::Result<String> {
    let mut list = String::from("[\n");
    for path in files(dist)? {
        let url = url(dist, &path);
        if !ONLINE_ONLY.contains(&url.as_str()) {
            let hash = BASE64_STANDARD.encode(Sha256::digest(fs::read(path)?));
            list += &format!("  ['{url}', 'sha256-{hash}'],\n");
        }
    }
    Ok(list + "]")
}

/// Returns the relative URL of a file.
fn url(dist: &Path, path: &Path) -> String {
    let path = path.strip_prefix(dist).unwrap_or(path);
    let names: Vec<_> = path.iter().map(|name| name.to_string_lossy()).collect();
    match names.join("/").as_str() {
        // Some servers redirect the name of the file to the folder
        "index.html" => "./".into(),
        url => url.into(),
    }
}

fn fill_in(path: &Path, placeholder: &str, value: &str) -> Result<(), Box<dyn Error>> {
    let text = fs::read_to_string(path)?;
    if !text.contains(placeholder) {
        return Err(format!("{} has no {placeholder}", path.display()).into());
    }
    fs::write(path, text.replace(placeholder, value))?;
    Ok(())
}
