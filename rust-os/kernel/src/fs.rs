//! Ramfs: berkas di memori. Tidak ada driver disk, jadi isinya hilang saat
//! reboot — cukup untuk menunjukkan syscall-like API dan dipakai jendela
//! "Berkas" di desktop.
//!
//! Ruang nama bersifat absolut (`/halo.txt`, `/docs/catatan.txt`). Direktori
//! hanya penanda; direktori induk dibuat otomatis saat menulis berkas.

use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use spin::Mutex;

/// Batas total isi berkas supaya ramfs tidak menghabiskan heap 16 MiB.
pub const MAX_BYTES: usize = 2 * 1024 * 1024;
pub const MAX_ENTRIES: usize = 64;
pub const MAX_PATH: usize = 96;

#[derive(Clone)]
enum Node {
    Dir,
    File(Vec<u8>),
}

static TREE: Mutex<BTreeMap<String, Node>> = Mutex::new(BTreeMap::new());

#[derive(Clone)]
pub struct Entry {
    pub path: String,
    pub dir: bool,
    pub size: usize,
}

/// Ubah `path` menjadi bentuk absolut tanpa `//`, `.`, atau `..`.
pub fn normalize(path: &str) -> Option<String> {
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            other => {
                if other.len() > 32 {
                    return None;
                }
                parts.push(other);
            }
        }
    }

    let mut out = String::from("/");
    for (index, part) in parts.iter().enumerate() {
        if index > 0 {
            out.push('/');
        }
        out.push_str(part);
    }
    if out.len() > MAX_PATH {
        return None;
    }
    Some(out)
}

fn parent_of(path: &str) -> Option<String> {
    if path == "/" {
        return None;
    }
    match path.rfind('/') {
        Some(0) => Some(String::from("/")),
        Some(index) => Some(path[..index].to_string()),
        None => None,
    }
}

fn used_bytes(tree: &BTreeMap<String, Node>) -> usize {
    tree.values()
        .map(|node| match node {
            Node::File(data) => data.len(),
            Node::Dir => 0,
        })
        .sum()
}

/// Buat direktori (termasuk induknya). Mengembalikan `false` kalau sudah ada.
pub fn mkdir(path: &str) -> Result<bool, &'static str> {
    let path = normalize(path).ok_or("path tidak sah")?;
    if path == "/" {
        return Ok(false);
    }
    let mut tree = TREE.lock();
    if tree.contains_key(&path) {
        return Err("sudah ada");
    }
    if tree.len() >= MAX_ENTRIES {
        return Err("ramfs penuh (batas entri)");
    }

    let mut chain: Vec<String> = Vec::new();
    let mut current = Some(path.clone());
    while let Some(dir) = current {
        if dir == "/" || tree.contains_key(&dir) {
            break;
        }
        chain.push(dir.clone());
        current = parent_of(&dir);
    }
    for dir in chain.iter().rev() {
        tree.insert(dir.clone(), Node::Dir);
    }
    Ok(true)
}

/// Tulis berkas, menimpa isi lama. Induk yang belum ada dibuat otomatis.
pub fn write(path: &str, data: &[u8]) -> Result<usize, &'static str> {
    let path = normalize(path).ok_or("path tidak sah")?;
    if path == "/" {
        return Err("path menunjuk direktori");
    }
    if data.len() > MAX_BYTES {
        return Err("berkas terlalu besar");
    }

    let tree = TREE.lock();
    let old = match tree.get(&path) {
        Some(Node::Dir) => return Err("path adalah direktori"),
        Some(Node::File(old)) => old.len(),
        None => 0,
    };
    let projected = used_bytes(&tree) - old + data.len();
    if projected > MAX_BYTES {
        return Err("ramfs penuh (batas ukuran)");
    }
    if !tree.contains_key(&path) && tree.len() >= MAX_ENTRIES {
        return Err("ramfs penuh (batas entri)");
    }
    drop(tree);

    if let Some(parent) = parent_of(&path) {
        let _ = mkdir(&parent);
    }

    let mut tree = TREE.lock();
    tree.insert(path, Node::File(data.to_vec()));
    Ok(data.len())
}

pub fn read(path: &str) -> Result<Vec<u8>, &'static str> {
    let path = normalize(path).ok_or("path tidak sah")?;
    let tree = TREE.lock();
    match tree.get(&path) {
        Some(Node::File(data)) => Ok(data.clone()),
        Some(Node::Dir) => Err("path adalah direktori"),
        None => Err("berkas tidak ada"),
    }
}

/// Hapus berkas atau direktori beserta isinya. Mengembalikan jumlah entri.
pub fn remove(path: &str) -> Result<usize, &'static str> {
    let path = normalize(path).ok_or("path tidak sah")?;
    if path == "/" {
        return Err("tidak bisa menghapus root");
    }
    let mut tree = TREE.lock();
    if !tree.contains_key(&path) {
        return Err("tidak ada");
    }

    let prefix = alloc::format!("{path}/");
    let doomed: Vec<String> = tree
        .keys()
        .filter(|key| key.as_str() == path || key.starts_with(&prefix))
        .cloned()
        .collect();
    for key in &doomed {
        tree.remove(key);
    }
    Ok(doomed.len())
}

/// Daftar isi satu direktori, diurutkan menurut nama.
pub fn list(dir: &str) -> Result<Vec<Entry>, &'static str> {
    let dir = normalize(dir).ok_or("path tidak sah")?;
    let tree = TREE.lock();

    if dir != "/" {
        match tree.get(&dir) {
            Some(Node::Dir) => {}
            Some(Node::File(_)) => return Err("bukan direktori"),
            None => return Err("direktori tidak ada"),
        }
    }

    let prefix = if dir == "/" {
        String::from("/")
    } else {
        alloc::format!("{dir}/")
    };

    let mut entries: Vec<Entry> = Vec::new();
    for (key, node) in tree.iter() {
        let Some(rest) = key.strip_prefix(&prefix) else {
            continue;
        };
        let name = match rest.find('/') {
            Some(index) => &rest[..index],
            None => rest,
        };
        if name.is_empty() {
            continue;
        }
        let is_direct_child = !rest.contains('/');
        let child_path = if dir == "/" {
            alloc::format!("/{name}")
        } else {
            alloc::format!("{dir}/{name}")
        };

        if let Some(existing) = entries.iter_mut().find(|entry| entry.path == child_path) {
            // Direktori yang juga muncul sebagai induk berkas: tetap direktori.
            if !is_direct_child {
                existing.dir = true;
                existing.size = 0;
            }
            continue;
        }

        let (child_dir, size) = match node {
            Node::Dir => (true, 0),
            Node::File(data) => (!is_direct_child, if is_direct_child { data.len() } else { 0 }),
        };
        entries.push(Entry {
            path: child_path,
            dir: child_dir,
            size,
        });
    }

    entries.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(entries)
}

/// (jumlah entri, byte terpakai)
pub fn usage() -> (usize, usize) {
    let tree = TREE.lock();
    (tree.len(), used_bytes(&tree))
}

/// Nama tanpa direktori, untuk ditampilkan di jendela.
pub fn basename(path: &str) -> &str {
    match path.rfind('/') {
        Some(index) if index + 1 < path.len() => &path[index + 1..],
        _ => path,
    }
}
