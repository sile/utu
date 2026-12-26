//! The `utu` binary.

#![forbid(unsafe_code)]

fn main() -> noargs::Result<()> {
    let mut args = noargs::raw_args();
    args.metadata_mut().app_name = env!("CARGO_PKG_NAME");
    args.metadata_mut().app_description = env!("CARGO_PKG_DESCRIPTION");

    if noargs::VERSION_FLAG.take(&mut args).is_present() {
        println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    noargs::HELP_FLAG.take_help(&mut args);

    // Each handler takes `RawArgs` by value and calls `finish` itself, so
    // that `utu spec --help` prints that command's help rather than running it
    // (the same shape `nokori`'s `main` uses).
    if noargs::cmd("spec")
        .doc("Print the specification of the utul format")
        .take(&mut args)
        .is_present()
    {
        return run_spec(args);
    }
    if noargs::cmd("check")
        .doc("Check that a document and the documents it names are valid")
        .take(&mut args)
        .is_present()
    {
        return run_check(args);
    }

    if let Some(help) = args.finish()? {
        print!("{help}");
    }
    Ok(())
}

fn run_spec(args: noargs::RawArgs) -> noargs::Result<()> {
    if let Some(help) = args.finish()? {
        print!("{help}");
        return Ok(());
    }

    print!("{}", utul::SPEC);
    Ok(())
}

fn run_check(mut args: noargs::RawArgs) -> noargs::Result<()> {
    let file: String = noargs::arg("<FILE>")
        .doc("Document to check")
        .example("main.json")
        .take(&mut args)
        .then(|a| a.value().parse())?;

    if let Some(help) = args.finish()? {
        print!("{help}");
        return Ok(());
    }

    let path = utul::DocumentPath::new(file)
        .ok_or("a path must be relative, and must not use `.` or `..`")?;
    utu::load(&path)?;
    Ok(())
}
