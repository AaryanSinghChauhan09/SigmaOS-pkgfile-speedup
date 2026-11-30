// SPDX-License-Identifier: GPL-3.0-or-later
use std::env;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("usage: sigmaos-pkgfile-speedup <command>");
        eprintln!("commands: add remove search find update clear list save load");
        return Ok(());
    }

    let mut cache = sigmaos_pkgfile_speedup::PkgfileCache::new();

    match args[0].as_str() {
        "add" => {
            if args.len() < 3 {
                return Err(
                    "usage: sigmaos-pkgfile-speedup add <package> <version> [files...]".into(),
                );
            }
            let mut pkg = sigmaos_pkgfile_speedup::PackageFile::new(&args[1], &args[2])?;
            for file in &args[3..] {
                pkg.add_file(file)?;
            }
            cache.add_package(pkg)?;
            println!("package '{}' added with {} files", args[1], args.len() - 3);
        }
        "remove" => {
            if args.len() != 2 {
                return Err("usage: sigmaos-pkgfile-speedup remove <package>".into());
            }
            cache.remove_package(&args[1])?;
            println!("package '{}' removed", args[1]);
        }
        "search" => {
            if args.len() != 2 {
                return Err("usage: sigmaos-pkgfile-speedup search <pattern>".into());
            }
            let results = cache.search_files(&args[1]);
            for r in &results {
                println!("{}", r);
            }
            println!("found {} matches", results.len());
        }
        "find" => {
            if args.len() != 2 {
                return Err("usage: sigmaos-pkgfile-speedup find <file>".into());
            }
            let packages = cache.find_packages_for_file(&args[1]);
            for p in &packages {
                println!("{}", p);
            }
            println!("found {} packages", packages.len());
        }
        "update" => {
            cache.update_timestamp();
            println!("cache timestamp updated to {}", cache.last_updated);
        }
        "clear" => {
            cache.clear();
            println!("cache cleared");
        }
        "list" => {
            for (name, pkg) in &cache.files {
                println!(
                    "{}: {} (version: {}, {} files)",
                    name,
                    pkg.package,
                    pkg.version,
                    pkg.files.len()
                );
            }
        }
        "save" => {
            let path = sigmaos_pkgfile_speedup::PkgfileCache::state_path();
            cache.save_to(&path)?;
            println!("cache saved to {}", path.display());
        }
        "load" => {
            let path = sigmaos_pkgfile_speedup::PkgfileCache::state_path();
            cache = sigmaos_pkgfile_speedup::PkgfileCache::load_from(&path)?;
            println!(
                "cache loaded from {} ({} packages)",
                path.display(),
                cache.files.len()
            );
        }
        _ => return Err(format!("unknown command: {}", args[0]).into()),
    }

    Ok(())
}
