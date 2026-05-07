use std::fmt;
use std::fs::{self, File};
use std::io::{self, BufReader, Read};
use std::path::{Path, PathBuf};

use bzip2::read::BzDecoder;
use flate2::read::GzDecoder;
use thiserror::Error;
use xz2::read::XzDecoder;
use zip::ZipArchive;

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum ArchiveKind {
    Zip,
    Tar,
    TarGz,
    TarBz2,
    TarXz,
    TarZstd,
}

impl ArchiveKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Zip => "zip",
            Self::Tar => "tar",
            Self::TarGz => "tar.gz",
            Self::TarBz2 => "tar.bz2",
            Self::TarXz => "tar.xz",
            Self::TarZstd => "tar.zst",
        }
    }
}

impl fmt::Display for ArchiveKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.label())
    }
}

#[derive(Debug, Error)]
pub enum PeelError {
    #[error("unsupported archive type: {0}")]
    UnsupportedArchive(PathBuf),
    #[error("archive entry has no safe output path: {0}")]
    UnsafeArchivePath(String),
    #[error("I/O error")]
    Io(#[from] io::Error),
    #[error("zip error")]
    Zip(#[from] zip::result::ZipError),
}

pub type Result<T> = std::result::Result<T, PeelError>;

pub const SUPPORTED_FORMATS: &[&str] = &[
    ".zip", ".tar", ".tar.gz", ".tgz", ".tar.bz2", ".tbz2", ".tar.xz", ".txz", ".tar.zst", ".tzst",
];

pub fn detect_archive(path: impl AsRef<Path>) -> Option<ArchiveKind> {
    let path = path.as_ref();
    detect_by_extension(path).or_else(|| detect_by_signature(path).ok().flatten())
}

pub fn default_output_dir(source: impl AsRef<Path>) -> PathBuf {
    let source = source.as_ref();
    let parent = source.parent().unwrap_or_else(|| Path::new("."));
    let file_name = source
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("archive");

    parent.join(archive_stem(file_name))
}

pub fn extract_archive(source: impl AsRef<Path>, destination: impl AsRef<Path>) -> Result<()> {
    let source = source.as_ref();
    let destination = destination.as_ref();
    fs::create_dir_all(destination)?;

    match detect_archive(source).ok_or_else(|| PeelError::UnsupportedArchive(source.to_owned()))? {
        ArchiveKind::Zip => extract_zip(source, destination),
        ArchiveKind::Tar => unpack_tar(File::open(source)?, destination),
        ArchiveKind::TarGz => unpack_tar(GzDecoder::new(File::open(source)?), destination),
        ArchiveKind::TarBz2 => unpack_tar(BzDecoder::new(File::open(source)?), destination),
        ArchiveKind::TarXz => unpack_tar(XzDecoder::new(File::open(source)?), destination),
        ArchiveKind::TarZstd => {
            let decoder = zstd::stream::read::Decoder::new(File::open(source)?)?;
            unpack_tar(decoder, destination)
        }
    }
}

fn archive_stem(file_name: &str) -> String {
    let lower_name = file_name.to_ascii_lowercase();
    let suffix = SUPPORTED_FORMATS
        .iter()
        .filter(|suffix| lower_name.ends_with(**suffix))
        .max_by_key(|suffix| suffix.len());

    if let Some(suffix) = suffix {
        let stem = &file_name[..file_name.len() - suffix.len()];
        if !stem.is_empty() {
            return stem.to_owned();
        }
    }

    Path::new(file_name)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .filter(|stem| !stem.is_empty())
        .unwrap_or("archive")
        .to_owned()
}

fn detect_by_extension(path: &Path) -> Option<ArchiveKind> {
    let file_name = path.file_name()?.to_string_lossy().to_ascii_lowercase();

    if file_name.ends_with(".tar.gz") || file_name.ends_with(".tgz") {
        Some(ArchiveKind::TarGz)
    } else if file_name.ends_with(".tar.bz2") || file_name.ends_with(".tbz2") {
        Some(ArchiveKind::TarBz2)
    } else if file_name.ends_with(".tar.xz") || file_name.ends_with(".txz") {
        Some(ArchiveKind::TarXz)
    } else if file_name.ends_with(".tar.zst") || file_name.ends_with(".tzst") {
        Some(ArchiveKind::TarZstd)
    } else if file_name.ends_with(".tar") {
        Some(ArchiveKind::Tar)
    } else if file_name.ends_with(".zip") {
        Some(ArchiveKind::Zip)
    } else {
        None
    }
}

fn detect_by_signature(path: &Path) -> io::Result<Option<ArchiveKind>> {
    let mut file = File::open(path)?;
    let mut buffer = [0; 512];
    let bytes_read = file.read(&mut buffer)?;
    let bytes = &buffer[..bytes_read];

    if bytes_read >= 262 && &bytes[257..262] == b"ustar" {
        return Ok(Some(ArchiveKind::Tar));
    }

    if let Some(kind) = infer::get(bytes)
        && kind.mime_type() == "application/zip"
    {
        return Ok(Some(ArchiveKind::Zip));
    }

    if bytes.starts_with(b"PK\x03\x04")
        || bytes.starts_with(b"PK\x05\x06")
        || bytes.starts_with(b"PK\x07\x08")
    {
        return Ok(Some(ArchiveKind::Zip));
    }

    Ok(None)
}

fn extract_zip(source: &Path, destination: &Path) -> Result<()> {
    let file = File::open(source)?;
    let reader = BufReader::new(file);
    let mut archive = ZipArchive::new(reader)?;

    for index in 0..archive.len() {
        let mut entry = archive.by_index(index)?;
        let Some(enclosed_name) = entry.enclosed_name() else {
            return Err(PeelError::UnsafeArchivePath(entry.name().to_owned()));
        };
        let output_path = destination.join(enclosed_name);

        if entry.is_dir() {
            fs::create_dir_all(&output_path)?;
            continue;
        }

        if let Some(parent) = output_path.parent() {
            fs::create_dir_all(parent)?;
        }

        let mut output = File::create(&output_path)?;
        io::copy(&mut entry, &mut output)?;

        #[cfg(unix)]
        if let Some(mode) = entry.unix_mode() {
            use std::os::unix::fs::PermissionsExt;

            fs::set_permissions(&output_path, fs::Permissions::from_mode(mode))?;
        }
    }

    Ok(())
}

fn unpack_tar<R: Read>(reader: R, destination: &Path) -> Result<()> {
    let mut archive = tar::Archive::new(reader);
    archive.unpack(destination)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error;
    use std::io::{Cursor, Write};
    use std::time::{SystemTime, UNIX_EPOCH};

    type TestResult = std::result::Result<(), Box<dyn Error>>;

    const FIXTURE_FILES: &[(&str, &[u8])] = &[
        ("root.txt", b"root file content\n"),
        ("nested/child.txt", b"nested file content\n"),
    ];

    #[derive(Debug, Clone, Copy)]
    enum FixtureArchiveKind {
        Zip,
        Tar,
        TarGz,
        TarBz2,
        TarXz,
        TarZstd,
    }

    struct TestDir {
        path: PathBuf,
    }

    impl TestDir {
        fn new() -> io::Result<Self> {
            let id = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos();
            let path =
                std::env::temp_dir().join(format!("peel-core-test-{}-{id}", std::process::id()));
            fs::create_dir_all(&path)?;
            Ok(Self { path })
        }

        fn join(&self, path: impl AsRef<Path>) -> PathBuf {
            self.path.join(path)
        }
    }

    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    #[test]
    fn detects_common_archive_extensions() {
        let cases = [
            ("app.zip", ArchiveKind::Zip),
            ("app.tar", ArchiveKind::Tar),
            ("app.tar.gz", ArchiveKind::TarGz),
            ("app.tgz", ArchiveKind::TarGz),
            ("app.tar.bz2", ArchiveKind::TarBz2),
            ("app.tbz2", ArchiveKind::TarBz2),
            ("app.tar.xz", ArchiveKind::TarXz),
            ("app.txz", ArchiveKind::TarXz),
            ("app.tar.zst", ArchiveKind::TarZstd),
            ("app.tzst", ArchiveKind::TarZstd),
        ];

        for (file_name, expected) in cases {
            assert_eq!(detect_by_extension(Path::new(file_name)), Some(expected));
        }
    }

    #[test]
    fn ignores_unknown_extensions() {
        assert_eq!(detect_by_extension(Path::new("notes.txt")), None);
    }

    #[test]
    fn derives_default_output_directory_from_archive_name() {
        assert_eq!(
            default_output_dir("Downloads/app.zip"),
            PathBuf::from("Downloads/app")
        );
        assert_eq!(
            default_output_dir("Downloads/app.tar.gz"),
            PathBuf::from("Downloads/app")
        );
        assert_eq!(default_output_dir("archive"), PathBuf::from("archive"));
    }

    #[test]
    fn extracts_every_supported_archive_extension() -> TestResult {
        let cases = [
            (".zip", ArchiveKind::Zip, FixtureArchiveKind::Zip),
            (".tar", ArchiveKind::Tar, FixtureArchiveKind::Tar),
            (".tar.gz", ArchiveKind::TarGz, FixtureArchiveKind::TarGz),
            (".tgz", ArchiveKind::TarGz, FixtureArchiveKind::TarGz),
            (".tar.bz2", ArchiveKind::TarBz2, FixtureArchiveKind::TarBz2),
            (".tbz2", ArchiveKind::TarBz2, FixtureArchiveKind::TarBz2),
            (".tar.xz", ArchiveKind::TarXz, FixtureArchiveKind::TarXz),
            (".txz", ArchiveKind::TarXz, FixtureArchiveKind::TarXz),
            (
                ".tar.zst",
                ArchiveKind::TarZstd,
                FixtureArchiveKind::TarZstd,
            ),
            (".tzst", ArchiveKind::TarZstd, FixtureArchiveKind::TarZstd),
        ];
        assert_eq!(cases.len(), SUPPORTED_FORMATS.len());

        let temp = TestDir::new()?;

        for (extension, expected_kind, fixture_kind) in cases {
            let archive = temp.join(format!("sample{extension}"));
            let output = temp.join(format!("out{}", extension.replace('.', "-")));

            write_fixture_archive(&archive, fixture_kind)?;

            assert_eq!(
                detect_archive(&archive),
                Some(expected_kind),
                "detected kind for {extension}"
            );

            extract_archive(&archive, &output)?;
            assert_extracted_fixture(&output)?;
        }

        Ok(())
    }

    fn write_fixture_archive(path: &Path, kind: FixtureArchiveKind) -> TestResult {
        match kind {
            FixtureArchiveKind::Zip => write_zip_archive(path),
            FixtureArchiveKind::Tar => {
                let file = File::create(path)?;
                write_tar_archive(file)?;
                Ok(())
            }
            FixtureArchiveKind::TarGz => {
                let file = File::create(path)?;
                let encoder = flate2::write::GzEncoder::new(file, flate2::Compression::default());
                let encoder = write_tar_archive(encoder)?;
                encoder.finish()?;
                Ok(())
            }
            FixtureArchiveKind::TarBz2 => {
                let file = File::create(path)?;
                let encoder = bzip2::write::BzEncoder::new(file, bzip2::Compression::default());
                let encoder = write_tar_archive(encoder)?;
                encoder.finish()?;
                Ok(())
            }
            FixtureArchiveKind::TarXz => {
                let file = File::create(path)?;
                let encoder = xz2::write::XzEncoder::new(file, 6);
                let encoder = write_tar_archive(encoder)?;
                encoder.finish()?;
                Ok(())
            }
            FixtureArchiveKind::TarZstd => {
                let file = File::create(path)?;
                let encoder = zstd::stream::write::Encoder::new(file, 0)?;
                let encoder = write_tar_archive(encoder)?;
                encoder.finish()?;
                Ok(())
            }
        }
    }

    fn write_zip_archive(path: &Path) -> TestResult {
        let file = File::create(path)?;
        let mut archive = zip::ZipWriter::new(file);
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);

        for (name, content) in FIXTURE_FILES {
            archive.start_file(*name, options)?;
            archive.write_all(content)?;
        }

        archive.finish()?;
        Ok(())
    }

    fn write_tar_archive<W: Write>(writer: W) -> io::Result<W> {
        let mut archive = tar::Builder::new(writer);

        for (name, content) in FIXTURE_FILES {
            let mut header = tar::Header::new_gnu();
            header.set_size(content.len() as u64);
            header.set_mode(0o644);
            header.set_cksum();
            archive.append_data(&mut header, name, Cursor::new(*content))?;
        }

        archive.finish()?;
        archive.into_inner()
    }

    fn assert_extracted_fixture(output: &Path) -> io::Result<()> {
        for (name, expected_content) in FIXTURE_FILES {
            let content = fs::read(output.join(name))?;
            assert_eq!(content, *expected_content, "content for {name}");
        }

        Ok(())
    }
}
