//! File access that also works without a disk.
//!
//! Natively every function is the matching `std::fs` call. In the browser (`wasm32`) there is no file system, so the
//! functions work on an in-memory tree: opening a project unpacks it there, importing an asset adds the file, "Save"
//! and "Export" read the tree back out as a download. Everything that touches project, asset or export files goes
//! through here, which keeps the editor code the same on both platforms.

use std::io;
use std::path::{Path, PathBuf};

#[cfg(not(target_arch = "wasm32"))]
mod imp {
    use super::*;

    pub fn read(path: &Path) -> io::Result<Vec<u8>> {
        std::fs::read(path)
    }
    pub fn write(path: &Path, data: &[u8]) -> io::Result<()> {
        std::fs::write(path, data)
    }
    pub fn create_dir_all(path: &Path) -> io::Result<()> {
        std::fs::create_dir_all(path)
    }
    pub fn exists(path: &Path) -> bool {
        path.exists()
    }
    pub fn is_dir(path: &Path) -> bool {
        path.is_dir()
    }
    pub fn dir_has_entries(path: &Path) -> bool {
        std::fs::read_dir(path).map(|mut d| d.next().is_some()).unwrap_or(false)
    }
    /// A number that changes whenever the file changes (nanoseconds since the epoch natively).
    pub fn version(path: &Path) -> u128 {
        std::fs::metadata(path)
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.duration_since(std::time::SystemTime::UNIX_EPOCH).ok())
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    }
    pub fn remove_file(path: &Path) -> io::Result<()> {
        std::fs::remove_file(path)
    }
    pub fn remove_dir_all(path: &Path) -> io::Result<()> {
        std::fs::remove_dir_all(path)
    }
    pub fn files_under(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
        fn walk(d: &Path, out: &mut Vec<(PathBuf, Vec<u8>)>) {
            if let Ok(rd) = std::fs::read_dir(d) {
                let mut entries: Vec<_> = rd.flatten().map(|e| e.path()).collect();
                entries.sort();
                for p in entries {
                    if p.is_dir() {
                        walk(&p, out);
                    } else if let Ok(b) = std::fs::read(&p) {
                        out.push((p, b));
                    }
                }
            }
        }
        let mut out = vec![];
        walk(dir, &mut out);
        out
    }
}

#[cfg(target_arch = "wasm32")]
mod imp {
    use super::*;
    use std::collections::BTreeMap;
    use std::sync::Mutex;

    struct Fs {
        files: BTreeMap<PathBuf, (Vec<u8>, u128)>,
        clock: u128,
    }
    static FS: Mutex<Fs> = Mutex::new(Fs { files: BTreeMap::new(), clock: 0 });

    fn fs() -> std::sync::MutexGuard<'static, Fs> {
        FS.lock().unwrap_or_else(|e| e.into_inner())
    }
    pub fn read(path: &Path) -> io::Result<Vec<u8>> {
        fs().files.get(path).map(|f| f.0.clone()).ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no such file"))
    }
    pub fn write(path: &Path, data: &[u8]) -> io::Result<()> {
        let mut f = fs();
        f.clock += 1;
        let v = f.clock;
        f.files.insert(path.to_path_buf(), (data.to_vec(), v));
        Ok(())
    }
    pub fn create_dir_all(_path: &Path) -> io::Result<()> {
        Ok(())
    }
    pub fn exists(path: &Path) -> bool {
        let f = fs();
        f.files.contains_key(path) || f.files.keys().any(|k| k.starts_with(path))
    }
    pub fn is_dir(path: &Path) -> bool {
        let f = fs();
        !f.files.contains_key(path) && f.files.keys().any(|k| k.starts_with(path))
    }
    pub fn dir_has_entries(path: &Path) -> bool {
        is_dir(path)
    }
    pub fn version(path: &Path) -> u128 {
        fs().files.get(path).map(|f| f.1).unwrap_or(0)
    }
    pub fn remove_file(path: &Path) -> io::Result<()> {
        let mut f = fs();
        if f.files.remove(path).is_none() {
            return Err(io::Error::new(io::ErrorKind::NotFound, "no such file"));
        }
        Ok(())
    }
    pub fn remove_dir_all(path: &Path) -> io::Result<()> {
        fs().files.retain(|k, _| !k.starts_with(path));
        Ok(())
    }
    pub fn files_under(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
        fs().files.iter().filter(|(k, _)| k.starts_with(dir)).map(|(k, v)| (k.clone(), v.0.clone())).collect()
    }
}

pub use imp::{create_dir_all, dir_has_entries, exists, files_under, is_dir, read, remove_dir_all, remove_file, version, write};

pub fn read_to_string(path: &Path) -> io::Result<String> {
    String::from_utf8(read(path)?).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

pub fn copy(from: &Path, to: &Path) -> io::Result<()> {
    let data = read(from)?;
    write(to, &data)
}

/// The folder the browser build keeps the open project in (there is no real location).
pub const WEB_PROJECT_DIR: &str = "/project";

// ---------------------------------------------------------------------------------------------------------------
// Zip files (project bundles and exports the browser downloads)
// ---------------------------------------------------------------------------------------------------------------

/// A zip archive holding `files`, with paths relative to `base` (files outside `base` are skipped).
pub fn zip_files(base: &Path, files: &[(PathBuf, Vec<u8>)]) -> Result<Vec<u8>, String> {
    use std::io::Write;
    let mut zw = zip::ZipWriter::new(io::Cursor::new(Vec::new()));
    let opts = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    for (p, data) in files {
        let Ok(rel) = p.strip_prefix(base) else { continue };
        let name = rel.to_string_lossy().replace('\\', "/");
        zw.start_file(name, opts).map_err(|e| e.to_string())?;
        zw.write_all(data).map_err(|e| e.to_string())?;
    }
    Ok(zw.finish().map_err(|e| e.to_string())?.into_inner())
}

/// The files of a zip archive: (path inside the archive, bytes). Directories and unsafe paths are skipped.
pub fn unzip(bytes: &[u8]) -> Result<Vec<(String, Vec<u8>)>, String> {
    use std::io::Read;
    let mut za = zip::ZipArchive::new(io::Cursor::new(bytes)).map_err(|e| format!("not a zip file: {e}"))?;
    let mut out = vec![];
    for i in 0..za.len() {
        let mut f = za.by_index(i).map_err(|e| e.to_string())?;
        if f.is_dir() {
            continue;
        }
        let Some(name) = f.enclosed_name() else { continue };
        let name = name.to_string_lossy().replace('\\', "/");
        let mut data = Vec::with_capacity(f.size() as usize);
        f.read_to_end(&mut data).map_err(|e| e.to_string())?;
        out.push((name, data));
    }
    Ok(out)
}

/// Put an opened file into the project folder. A zip is unpacked (its `.lvstudio` is the project); anything else is
/// taken to be the project file itself. Returns the path of the project file.
pub fn unpack_project(dir: &Path, file_name: &str, bytes: &[u8]) -> Result<PathBuf, String> {
    let _ = remove_dir_all(dir);
    if bytes.starts_with(b"PK") {
        let files = unzip(bytes)?;
        let mut project = None;
        for (name, data) in files {
            let path = dir.join(&name);
            if let Some(parent) = path.parent() {
                create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            write(&path, &data).map_err(|e| e.to_string())?;
            if project.is_none() && name.ends_with(".lvstudio") && !name.contains('/') {
                project = Some(path);
            }
        }
        project.ok_or_else(|| "the zip has no .lvstudio project file at its top level".to_string())
    } else {
        let name = if file_name.is_empty() { "project.lvstudio" } else { file_name };
        let path = dir.join(name);
        create_dir_all(dir).map_err(|e| e.to_string())?;
        write(&path, bytes).map_err(|e| e.to_string())?;
        Ok(path)
    }
}

/// What "Save" downloads: the project file alone when it has no assets, else a zip with the project file and
/// `assets/`. Returns (download name, bytes).
pub fn bundle_project(dir: &Path, project_name: &str, json: &str, asset_paths: &[String]) -> Result<(String, Vec<u8>), String> {
    let stem = crate::ops::sanitize_name(project_name);
    let have: Vec<(PathBuf, Vec<u8>)> = asset_paths.iter().filter_map(|a| read(&dir.join(a)).ok().map(|b| (dir.join(a), b))).collect();
    if have.is_empty() {
        return Ok((format!("{stem}.lvstudio"), json.as_bytes().to_vec()));
    }
    let mut files = vec![(dir.join(format!("{stem}.lvstudio")), json.as_bytes().to_vec())];
    files.extend(have);
    Ok((format!("{stem}.zip"), zip_files(dir, &files)?))
}
