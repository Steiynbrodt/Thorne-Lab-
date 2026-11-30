//! Collision-safe names for research exports.

use std::{
    ffi::{OsStr, OsString},
    fs::File,
    io::{self, BufWriter, Write},
    path::{Path, PathBuf},
};

/// Reserve a path atomically. An existing name advances to the next numbered name.
pub fn create_numbered(path: &Path) -> io::Result<(PathBuf, File)> {
    match File::create_new(path) {
        Ok(file) => return Ok((path.to_owned(), file)),
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
        Err(error) => return Err(error),
    }

    let stem = path.file_stem().ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidInput, "Output path needs a filename.")
    })?;
    let (base, mut number) = stem
        .to_str()
        .and_then(|name| name.rsplit_once('-'))
        .and_then(|(base, suffix)| {
            suffix
                .parse::<u64>()
                .ok()
                .map(|number| (OsStr::new(base), number))
        })
        .unwrap_or((stem, 0));
    loop {
        number = number.checked_add(1).ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::AlreadyExists,
                "No higher output suffix is available.",
            )
        })?;
        let mut name = OsString::from(base);
        name.push(format!("-{number}"));
        if let Some(extension) = path.extension() {
            name.push(".");
            name.push(extension);
        }
        let candidate = path.with_file_name(name);
        match File::create_new(&candidate) {
            Ok(file) => return Ok((candidate, file)),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    }
}

pub fn write_numbered(
    path: &Path,
    write: impl FnOnce(&mut BufWriter<File>) -> io::Result<()>,
) -> io::Result<PathBuf> {
    let (destination, file) = create_numbered(path)?;
    let mut writer = BufWriter::new(file);
    (|| {
        write(&mut writer)?;
        writer.flush()
    })()
    .map_err(|error| io::Error::new(error.kind(), format!("{}: {error}", destination.display())))?;
    Ok(destination)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs,
        time::{SystemTime, UNIX_EPOCH},
    };

    #[test]
    fn retries_increment_existing_suffixes_without_overwriting() {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let directory =
            std::env::temp_dir().join(format!("thorne-numbered-{}-{nonce}", std::process::id()));
        fs::create_dir(&directory).unwrap();
        let requested = directory.join("experiment.csv");
        let save = |path: &Path, value: &str| {
            write_numbered(path, |file| file.write_all(value.as_bytes())).unwrap()
        };
        assert_eq!(save(&requested, "original"), requested);
        let first = save(&requested, "first");
        assert_eq!(first, directory.join("experiment-1.csv"));
        let second = save(&first, "second");
        assert_eq!(second, directory.join("experiment-2.csv"));
        let third = save(&requested, "third");
        assert_eq!(third, directory.join("experiment-3.csv"));
        for (path, expected) in [
            (requested, "original"),
            (first, "first"),
            (second, "second"),
            (third, "third"),
        ] {
            assert_eq!(fs::read_to_string(path).unwrap(), expected);
        }
        let missing_parent = directory.join("missing").join("export.csv");
        assert_eq!(
            create_numbered(&missing_parent).unwrap_err().kind(),
            io::ErrorKind::NotFound
        );
        fs::remove_dir_all(directory).unwrap();
    }
}
