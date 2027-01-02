//! Offline simulations only. Arguments are 117 export directories in ascending version order.
mod archives;
mod compare;
mod migration;
mod preview;
mod resources;
mod simulate;
mod snapshot;
mod spans;
use snapshot::Snapshot;
use std::{fs, path::Path};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn main() -> Result<()> {
    let args = std::env::args_os().skip(1).collect::<Vec<_>>();
    if let [arg] = args.as_slice()
        && (arg == "--help" || arg == "-h")
    {
        println!(
            "Anno 117 offline XML research. All output directories must be new.\n\
          archives NEW_DIR GAME_ROOT SOURCE_EXPORT TARGET_EXPORT GUID\n\
          learn NEW_DIR SOURCE_EXPORT TARGET_EXPORT\n\
          preview NEW_DIR TARGET_EXPORT MIGRATION_TSV MOD_XML [SOURCE_EXPORT]\n\
          NEW_DIR EXPORT_1.6 EXPORT_2.0 EXPORT_2.1 EXPORT_3.0.2\n\
          Each export holds assets.xml, templates.xml, properties.xml and optionally properties-meta.xml."
        );
        return Ok(());
    }
    if args.first().is_some_and(|a| a == "archives") {
        let [_, out, game, src, dst, guid] = args.as_slice() else {
            return Err("archives NEW_DIR GAME_ROOT SOURCE_EXPORT TARGET_EXPORT GUID".into());
        };
        return archives::run(
            Path::new(out),
            Path::new(game),
            Path::new(src),
            Path::new(dst),
            guid.to_str().ok_or("invalid GUID")?.parse()?,
        );
    }
    if args.first().is_some_and(|a| a == "learn") {
        let [_, out, src, dst] = args.as_slice() else {
            return Err("learn NEW_DIR SOURCE TARGET".into());
        };
        let out = Path::new(out);
        fs::create_dir(out)?;
        let a = Snapshot::load(Path::new(src))?;
        let b = Snapshot::load(Path::new(dst))?;
        compare::compare(out, &a, &b)?;
        metadata(out, Path::new(src), Path::new(dst))?;
        fs::write(out.join("migration.tsv"), migration::build(&a, &b)?)?;
        return Ok(());
    }
    if args.first().is_some_and(|a| a == "preview") {
        let [_, out, target, table, file, rest @ ..] = args.as_slice() else {
            return Err("preview NEW_DIR TARGET TABLE MODFILE [SOURCE]".into());
        };
        if rest.len() > 1 {
            return Err("extra arguments".into());
        }
        return preview::run(
            Path::new(out),
            Path::new(target),
            Path::new(table),
            Path::new(file),
            rest.first().map(Path::new),
        );
    }
    let [out, a, b, c, d] = args.as_slice() else {
        return Err("expected NEW_DIRECTORY export_1.6 export_2.0 export_2.1 export_3.0.2".into());
    };
    let out = Path::new(out);
    fs::create_dir(out)?;
    let mut snapshots = Vec::new();
    let versions = ["1.6", "2.0", "2.1", "3.0.2"];
    let inputs = [a, b, c, d].map(Path::new);
    for (name, dir) in versions.iter().zip(inputs) {
        let data = Snapshot::load(Path::new(dir))?;
        println!("{name} {} GUIDs", data.records.len());
        snapshots.push(data)
    }
    for (a, b) in [(0, 1), (1, 2), (2, 3), (0, 2), (0, 3), (1, 3)] {
        let pair = format!("{}-{}", versions[a], versions[b]);
        let dir = out.join(&pair);
        fs::create_dir(&dir)?;
        let from = &snapshots[a];
        let to = &snapshots[b];
        compare::compare(&dir, from, to)?;
        metadata(&dir, inputs[a], inputs[b])?;
        simulate::suite(&dir, from, to)?;
        println!("{pair} complete");
    }
    simulate::routes(out, &snapshots, &versions)?;
    Ok(())
}
fn metadata(out: &Path, from: &Path, to: &Path) -> Result<()> {
    if from.join("properties-meta.xml").try_exists()?
        && to.join("properties-meta.xml").try_exists()?
    {
        compare::types(out, from, to)?;
    } else {
        eprintln!("No paired properties-meta.xml exports. Declaration comparison omitted.")
    }
    Ok(())
}
