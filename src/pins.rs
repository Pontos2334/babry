//! 贴图进程各自持有一个私有会话端点。按已显示的图像去重，关闭后可再次贴出。
use crate::{
    clip_pin::{self, PreparedPin},
    config, daemon,
    shm_image::ShmImage,
};
use std::{
    collections::HashSet,
    fs::{self, File},
    hash::{DefaultHasher, Hash, Hasher},
    io,
    os::{
        fd::{AsRawFd, RawFd},
        unix::net::UnixDatagram,
    },
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

fn directory() -> Result<PathBuf, String> {
    let path = daemon::socket_path()?;
    let dir = path.parent().ok_or("缺少会话目录")?;
    daemon::private_directory(dir)?;
    Ok(dir.to_owned())
}

fn fingerprint(image: &ShmImage) -> u64 {
    let mut hash = DefaultHasher::new();
    (image.width(), image.height()).hash(&mut hash);
    hash.write(image.bytes());
    hash.finish()
}

pub struct Control {
    socket: UnixDatagram,
    path: PathBuf,
    pub offset: i32,
}

impl Control {
    fn bind(dir: &Path, image: &ShmImage, count: usize) -> io::Result<Self> {
        let path = dir.join(format!(
            "p-{:016x}-{}",
            fingerprint(image),
            std::process::id()
        ));
        let socket = UnixDatagram::bind(&path)?;
        socket.set_nonblocking(true)?;
        Ok(Self {
            socket,
            path,
            offset: (count % 7) as i32 * 24,
        })
    }
    pub fn register(image: &ShmImage) -> Option<Self> {
        let dir = directory().ok()?;
        let _guard = lock(&dir).ok()?;
        let (_, count) = clients(&dir, false).ok()?;
        Self::bind(&dir, image, count).ok()
    }
    pub fn fd(&self) -> RawFd {
        self.socket.as_raw_fd()
    }
    pub fn closed(&self) -> bool {
        let mut buf = [0; 2];
        matches!(self.socket.recv(&mut buf),Ok(1) if buf[0]==1)
    }
}
impl Drop for Control {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

fn clients(dir: &Path, close: bool) -> io::Result<(HashSet<u64>, usize)> {
    let mut hashes = HashSet::new();
    let mut count = 0usize;
    let mut first_error = None;
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name();
        let Some((hash, pid)) = name
            .to_str()
            .and_then(|s| s.strip_prefix("p-"))
            .and_then(|s| s.split_once('-'))
        else {
            continue;
        };
        let (Ok(hash), Ok(_)) = (u64::from_str_radix(hash, 16), pid.parse::<u32>()) else {
            continue;
        };
        let socket = UnixDatagram::unbound()?;
        match socket.connect(entry.path()) {
            Ok(()) => {
                if close {
                    match socket.send(&[1]) {
                        Ok(_) => {}
                        Err(e)
                            if matches!(
                                e.kind(),
                                io::ErrorKind::ConnectionRefused | io::ErrorKind::NotFound
                            ) =>
                        {
                            let _ = fs::remove_file(entry.path());
                            continue;
                        }
                        Err(e) => {
                            if first_error.is_none() {
                                first_error = Some(e);
                            }
                            continue;
                        }
                    }
                }
                hashes.insert(hash);
                count += 1;
            }
            Err(e) if e.kind() == io::ErrorKind::ConnectionRefused => {
                let _ = fs::remove_file(entry.path());
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => {
                if first_error.is_none() {
                    first_error = Some(e);
                }
            }
        }
    }
    if let Some(err) = first_error {
        return Err(err);
    }
    Ok((hashes, count))
}

fn lock(dir: &Path) -> Result<File, String> {
    let file = File::options()
        .create(true)
        .write(true)
        .truncate(false)
        .open(dir.join("pins.lock"))
        .map_err(|e| e.to_string())?;
    file.lock().map_err(|e| e.to_string())?;
    Ok(file)
}

pub fn close_all() -> Result<(), String> {
    let dir = directory()?;
    let _guard = lock(&dir)?;
    clients(&dir, true)
        .map(|_| ())
        .map_err(|e| format!("关闭贴图失败：{e}"))
}

fn history_ids(list: &str) -> impl Iterator<Item = u64> + '_ {
    list.lines()
        .filter_map(|line| {
            let (id, preview) = line.split_once('\t')?;
            let info = preview.strip_prefix("[[ binary data ")?;
            info.split_whitespace()
                .any(|part| matches!(part, "png" | "jpeg" | "jpg" | "gif" | "webp" | "bmp"))
                .then(|| id.parse().ok())
                .flatten()
        })
        .take(32)
}

fn history_image(id: u64) -> Option<PreparedPin> {
    let data = Command::new("cliphist")
        .args(["decode", &id.to_string()])
        .stdin(Stdio::null())
        .output()
        .ok()?;
    if !data.status.success() {
        return None;
    }
    clip_pin::prepare_image(&data.stdout).ok()
}

fn screenshots() -> Vec<PathBuf> {
    let mut paths = Vec::new();
    if let Ok(dir) =
        config::resolve_save_dir(None).and_then(|d| fs::read_dir(d).map_err(|e| e.to_string()))
    {
        for entry in dir.flatten() {
            let name = entry.file_name();
            if name
                .to_str()
                .is_some_and(|s| s.starts_with("babry-") && s.ends_with(".png"))
                && entry.file_type().is_ok_and(|f| f.is_file())
            {
                paths.push(entry.path());
            }
        }
    }
    paths.sort_unstable_by(|a, b| b.cmp(a));
    paths.truncate(32);
    paths
}

fn unseen(pin: PreparedPin, active: &HashSet<u64>) -> Option<PreparedPin> {
    if !active.contains(&fingerprint(&pin.image)) {
        return Some(pin);
    }
    if pin.delete_on_exit {
        let _ = fs::remove_file(pin.path);
    }
    None
}

pub fn next(screen: (u32, u32), scale: f32) -> Result<(PreparedPin, Control), String> {
    let dir = directory()?;
    // 锁只覆盖选图和注册，连续按键不会同时拿到同一张图。
    let _guard = lock(&dir)?;
    let (active, count) = clients(&dir, false).map_err(|e| e.to_string())?;
    let settings = config::EditorSettings::load(false)?.0;
    let history = settings.pin_history;
    let current = clip_pin::prepare_with_limit(screen, scale, settings.text_lines);
    let pin = if history {
        current
            .ok()
            .and_then(|p| unseen(p, &active))
            .or_else(|| {
                let data = Command::new("cliphist")
                    .arg("list")
                    .stdin(Stdio::null())
                    .output()
                    .ok()?;
                let list = String::from_utf8_lossy(&data.stdout);
                history_ids(&list)
                    .filter_map(history_image)
                    .find_map(|p| unseen(p, &active))
            })
            .or_else(|| {
                screenshots().into_iter().find_map(|path| {
                    let image = ShmImage::read_png(&path).ok()?;
                    unseen(
                        PreparedPin {
                            image,
                            path,
                            delete_on_exit: false,
                        },
                        &active,
                    )
                })
            })
            .ok_or("没有更多可贴出的图片")?
    } else {
        current?
    };
    let control = Control::bind(&dir, &pin.image, count).map_err(|e| {
        if pin.delete_on_exit {
            let _ = fs::remove_file(&pin.path);
        }
        format!("注册贴图失败：{e}")
    })?;
    Ok((pin, control))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_image_entries_are_decoded() {
        let list = "4\ttext png\n3\t[[ binary data 5 KiB png 24x24 ]]\n2\t[[ binary data 100 KiB ]]\n1\t[[ binary data 8 KiB jpeg 40x40 ]]";
        assert_eq!(history_ids(list).collect::<Vec<_>>(), vec![3, 1]);
    }
    #[test]
    fn closing_is_session_local_and_releases_history() {
        let dir = tempfile::tempdir().unwrap();
        let a = ShmImage::new(12, 12, 48).unwrap();
        let b = ShmImage::new(14, 12, 56).unwrap();
        let first = Control::bind(dir.path(), &a, 0).unwrap();
        let second = Control::bind(dir.path(), &b, 1).unwrap();
        let (active, count) = clients(dir.path(), false).unwrap();
        assert_eq!(active.len(), 2);
        assert_eq!(count, 2);
        assert!(!first.closed());
        assert!(active.contains(&fingerprint(&a)));
        // 残留的死套接字不会阻断其余贴图的关闭与清理。
        let stale = dir.path().join("p-0000000000000001-999999");
        let dead = UnixDatagram::bind(&stale).unwrap();
        drop(dead);
        clients(dir.path(), true).unwrap();
        assert!(!stale.exists());
        assert!(first.closed() && second.closed());
        drop((first, second));
        let (active, count) = clients(dir.path(), false).unwrap();
        assert!(active.is_empty() && count == 0);
    }
}
